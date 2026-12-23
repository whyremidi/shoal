#include "rive/animation/linear_animation_instance.hpp"
#include "rive/animation/state_machine_instance.hpp"
#include "rive/artboard.hpp"
#include "rive/audio/audio_engine.hpp"
#include "rive/event.hpp"
#include "rive/input/focus_manager.hpp"
#include "rive/input/focusable.hpp"
#include "rive/input/gamepad_snapshot.hpp"
#include "rive/input/scene_keys.hpp"
#include "rive/semantic/semantic_manager.hpp"
#include "rive/semantic/semantic_role.hpp"
#include "rive/assets/file_asset.hpp"
#include "rive/component.hpp"
#include "rive/file.hpp"
#include "rive/file_asset_loader.hpp"
#include "rive/viewmodel/viewmodel.hpp"
#include "rive/viewmodel/viewmodel_instance.hpp"
#include "rive/hit_info.hpp"
#include "rive/layout.hpp"
#include "rive/math/aabb.hpp"
#include "rive/renderer.hpp"
#include "rive/scene.hpp"
#include "rive/span.hpp"
#include "rive/simple_array.hpp"
#include "utils/no_op_factory.hpp"
#include "utils/no_op_renderer.hpp"

#include <rive/renderer/cmd/deferred_canvas_host.hpp>
#include <rive/renderer/gl/render_context_gl_impl.hpp>
#include <rive/renderer/gl/render_target_gl.hpp>
#include <rive/renderer/render_canvas.hpp>
#include <rive/renderer/rive_renderer.hpp>

#include "glad_custom.h"

#include <EGL/egl.h>
#include <EGL/eglext.h>

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <memory>
#include <string>
#include <vector>

using namespace rive;

namespace
{
std::string g_error = "ok";

void set_error(char* err, size_t err_len, const std::string& message)
{
    g_error = message;
    if (err && err_len)
    {
        std::snprintf(err, err_len, "%s", message.c_str());
    }
}

struct Player
{
    rcp<File> file;
    std::unique_ptr<ArtboardInstance> artboard;
    std::unique_ptr<LinearAnimationInstance> animation;
    std::unique_ptr<StateMachineInstance> machine;
    std::vector<uint8_t> bytes;
    bool holdPose = false;
    std::string hitName;
    rcp<FileAssetLoader> loader;
    rcp<AudioEngine> audio;
    std::vector<std::string> events;
    SceneKeys keys;
    std::string semanticsJson;
    bool sawFocus = false;
    bool focusCleared = false;
};

static void attach_audio(Player* player, uint32_t sample_rate)
{
#ifdef WITH_RIVE_AUDIO
    if (!player || !player->artboard)
    {
        return;
    }
    if (!player->audio || (sample_rate != 0 && player->audio->sampleRate() != sample_rate))
    {
        player->audio = AudioEngine::Make(AudioEngine::defaultNumChannels,
                                          sample_rate == 0 ? AudioEngine::defaultSampleRate : sample_rate);
    }
    if (player->audio)
    {
        player->artboard->audioEngine(player->audio);
    }
#else
    (void)player;
    (void)sample_rate;
#endif
}

static void harvest_events(Player* player)
{
    if (!player || !player->machine)
    {
        return;
    }
    for (size_t i = 0; i < player->machine->reportedEventCount(); ++i)
    {
        Event* event = player->machine->reportedEventAt(i).event();
        if (event)
        {
            player->events.push_back(event->name());
        }
    }
}

void bind_default_view_model(Player* player)
{
    if (!player || !player->file || !player->artboard)
    {
        return;
    }
    for (ViewModel* viewModel : player->file->globalViewModels())
    {
        if (viewModel == nullptr)
        {
            continue;
        }
        auto global = player->file->createDefaultViewModelInstance(viewModel);
        if (global)
        {
            player->artboard->setGlobalViewModelInstance(viewModel->name(), global);
        }
    }
    auto instance = player->file->createDefaultViewModelInstance(player->artboard.get());
    if (!instance)
    {
        return;
    }
    player->artboard->bindViewModelInstance(instance);
    if (player->machine)
    {
        player->machine->bindViewModelInstance(instance);
    }
}

class DirectoryAssetLoader : public FileAssetLoader
{
public:
    explicit DirectoryAssetLoader(std::string root) : m_root(std::move(root)) {}

    bool loadContents(FileAsset& asset, Span<const uint8_t> inBandBytes, Factory* factory) override
    {
        if (!inBandBytes.empty())
        {
            return decode(asset, inBandBytes, factory);
        }
        if (m_root.empty())
        {
            return false;
        }
        std::vector<std::filesystem::path> candidates;
        std::filesystem::path root(m_root);
        std::string unique = asset.uniqueFilename();
        std::string named = asset.name();
        candidates.push_back(root / unique);
        candidates.push_back(root / "assets" / unique);
        if (!named.empty())
        {
            candidates.push_back(root / named);
            candidates.push_back(root / "assets" / named);
            if (named.find('.') == std::string::npos)
            {
                for (const char* extension : {".wav", ".mp3", ".flac", ".blob"})
                {
                    candidates.push_back(root / (named + extension));
                    candidates.push_back(root / "assets" / (named + extension));
                }
            }
        }
        auto matches_asset = [&](const std::string& filename) {
            if (filename == unique || (!named.empty() && filename == named))
            {
                return true;
            }
            if (named.empty())
            {
                return false;
            }
            auto dot = filename.rfind('.');
            if (dot == std::string::npos || dot == 0)
            {
                return false;
            }
            return filename.substr(0, dot) == named;
        };
        auto add_directory_matches = [&](const std::filesystem::path& dir) {
            std::error_code scan_error;
            if (!std::filesystem::is_directory(dir, scan_error))
            {
                return;
            }
            for (const auto& entry : std::filesystem::directory_iterator(dir, scan_error))
            {
                if (!entry.is_regular_file(scan_error))
                {
                    continue;
                }
                auto filename = entry.path().filename().string();
                if (matches_asset(filename))
                {
                    candidates.push_back(entry.path());
                }
            }
        };
        add_directory_matches(root);
        add_directory_matches(root / "assets");
        std::error_code error;
        if (std::filesystem::is_directory(root, error))
        {
            for (const auto& entry : std::filesystem::directory_iterator(root, error))
            {
                if (!entry.is_directory())
                {
                    continue;
                }
                auto filename = entry.path().filename().string();
                if (filename.size() > 7 && filename.compare(filename.size() - 7, 7, ".assets") == 0)
                {
                    candidates.push_back(entry.path() / unique);
                    if (!named.empty())
                    {
                        candidates.push_back(entry.path() / named);
                    }
                    add_directory_matches(entry.path());
                }
            }
        }
        for (const auto& path : candidates)
        {
            std::ifstream input(path, std::ios::binary);
            if (!input)
            {
                continue;
            }
            std::vector<uint8_t> bytes((std::istreambuf_iterator<char>(input)), std::istreambuf_iterator<char>());
            if (bytes.empty())
            {
                continue;
            }
            if (decode(asset, Span<const uint8_t>(bytes.data(), bytes.size()), factory))
            {
                return true;
            }
        }
        return false;
    }

private:
    bool decode(FileAsset& asset, Span<const uint8_t> bytes, Factory* factory)
    {
        SimpleArray<uint8_t> copy(bytes.size());
        if (!bytes.empty())
        {
            std::memcpy(copy.data(), bytes.data(), bytes.size());
        }
        return asset.decode(copy, factory);
    }

    std::string m_root;
};

bool g_glReady = false;
EGLDisplay g_display = EGL_NO_DISPLAY;
EGLContext g_context = EGL_NO_CONTEXT;
EGLSurface g_surface = EGL_NO_SURFACE;
std::unique_ptr<gpu::RenderContext> g_renderContext;
uint32_t g_surfaceWidth = 0;
uint32_t g_surfaceHeight = 0;

gpu::RenderTarget* g_frameTarget = nullptr;
gpu::RenderContext::FrameDescriptor g_frame;
RiveRenderer* g_liveRenderer = nullptr;
std::unique_ptr<RiveRenderer> g_compositeRenderer;
bool g_frameOpen = false;

class ImmediateCanvasHost : public cmd::DeferredCanvasHost
{
public:
    rcp<gpu::RenderCanvas> makeContentCanvas(uint32_t width, uint32_t height) override
    {
        auto canvas = g_renderContext->makeRenderCanvas(width, height);
        if (canvas)
        {
            g_renderContext->impl()->ensureCanvasBacking(canvas.get());
        }
        return canvas;
    }

    rcp<gpu::RenderCanvas> makeUnboundContentCanvas(uint32_t width, uint32_t height) override
    {
        return makeContentCanvas(width, height);
    }

    rcp<RenderImage> contentCanvasImage(gpu::RenderCanvas* canvas) override
    {
        if (canvas == nullptr)
        {
            return nullptr;
        }
        return ref_rcp(canvas->renderImage());
    }

    Renderer* compositeRenderer(Renderer* current) override
    {
        (void)current;
        g_compositeRenderer = std::make_unique<RiveRenderer>(g_renderContext.get());
        if (g_liveRenderer != nullptr)
        {
            g_liveRenderer->copyClipTo(g_compositeRenderer.get());
            g_liveRenderer->copyColorModulationTo(g_compositeRenderer.get());
        }
        return g_compositeRenderer.get();
    }

    Renderer* beginCanvasContent(gpu::RenderCanvas* canvas, uint32_t clearColor) override
    {
        if (canvas == nullptr || g_renderContext == nullptr)
        {
            return nullptr;
        }
        g_renderContext->impl()->ensureCanvasBacking(canvas);
        if (canvas->renderTarget() == nullptr)
        {
            return nullptr;
        }
        if (g_frameOpen && g_frameTarget != nullptr)
        {
            g_renderContext->flush({.renderTarget = g_frameTarget});
            g_frameOpen = false;
        }
        gpu::RenderContext::FrameDescriptor frame;
        frame.renderTargetWidth = canvas->width();
        frame.renderTargetHeight = canvas->height();
        frame.loadAction = gpu::LoadAction::clear;
        frame.clearColor = clearColor;
        frame.msaaSampleCount = 1;
        g_renderContext->beginFrame(frame);
        g_canvasRenderer = std::make_unique<RiveRenderer>(g_renderContext.get());
        m_canvas = canvas;
        return g_canvasRenderer.get();
    }

    void endCanvasContent(gpu::RenderCanvas* canvas) override
    {
        if (m_canvas == nullptr || canvas != m_canvas)
        {
            return;
        }
        g_renderContext->flush({.renderTarget = canvas->renderTarget()});
        g_canvasRenderer.reset();
        m_canvas = nullptr;
        if (g_frameTarget != nullptr)
        {
            auto resume = g_frame;
            resume.loadAction = gpu::LoadAction::preserveRenderTarget;
            g_renderContext->beginFrame(resume);
            g_frameOpen = true;
        }
    }

private:
    gpu::RenderCanvas* m_canvas = nullptr;
    std::unique_ptr<RiveRenderer> g_canvasRenderer;
};

class HostFactory : public Factory
{
public:
    explicit HostFactory(gpu::RenderContext* context) : m_context(context) {}

    cmd::DeferredCanvasHost* canvasContentHost() override { return &m_host; }
    Factory* renderContext() override { return m_context; }

    rcp<RenderBuffer> makeRenderBuffer(RenderBufferType type, RenderBufferFlags flags, size_t size) override
    {
        return m_context->makeRenderBuffer(type, flags, size);
    }
    rcp<RenderShader> makeLinearGradient(float sx, float sy, float ex, float ey, const ColorInt colors[], const float stops[], size_t count) override
    {
        return m_context->makeLinearGradient(sx, sy, ex, ey, colors, stops, count);
    }
    rcp<RenderShader> makeRadialGradient(float cx, float cy, float radius, const ColorInt colors[], const float stops[], size_t count) override
    {
        return m_context->makeRadialGradient(cx, cy, radius, colors, stops, count);
    }
    rcp<RenderShader> makeAngularGradient(const ColorInt colors[], const float stops[], size_t count) override
    {
        return m_context->makeAngularGradient(colors, stops, count);
    }
    rcp<RenderPath> makeRenderPath(RawPath& path, FillRule rule) override
    {
        return m_context->makeRenderPath(path, rule);
    }
    rcp<RenderPath> makeEmptyRenderPath() override { return m_context->makeEmptyRenderPath(); }
    rcp<RenderPaint> makeRenderPaint() override { return m_context->makeRenderPaint(); }
    rcp<RenderImage> decodeImage(Span<const uint8_t> bytes) override { return m_context->decodeImage(bytes); }

private:
    gpu::RenderContext* m_context;
    ImmediateCanvasHost m_host;
};

std::unique_ptr<HostFactory> g_hostFactory;

bool ensure_gl()
{
    if (g_glReady)
    {
        return g_renderContext != nullptr;
    }
    g_glReady = true;
    g_display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
    if (g_display == EGL_NO_DISPLAY)
    {
        g_error = "EGL display unavailable";
        return false;
    }
    if (!eglInitialize(g_display, nullptr, nullptr))
    {
        g_error = "EGL initialize failed";
        return false;
    }
    const EGLint configAttribs[] = {EGL_SURFACE_TYPE,
                                    EGL_PBUFFER_BIT,
                                    EGL_RENDERABLE_TYPE,
                                    EGL_OPENGL_ES3_BIT,
                                    EGL_COLOR_BUFFER_TYPE,
                                    EGL_RGB_BUFFER,
                                    EGL_RED_SIZE,
                                    8,
                                    EGL_GREEN_SIZE,
                                    8,
                                    EGL_BLUE_SIZE,
                                    8,
                                    EGL_ALPHA_SIZE,
                                    8,
                                    EGL_NONE};
    EGLConfig config;
    EGLint num = 0;
    if (!eglChooseConfig(g_display, configAttribs, &config, 1, &num) || num < 1)
    {
        g_error = "EGL config unavailable";
        return false;
    }
    const EGLint pbufferAttribs[] = {EGL_WIDTH, 16, EGL_HEIGHT, 16, EGL_NONE};
    g_surface = eglCreatePbufferSurface(g_display, config, pbufferAttribs);
    if (!eglBindAPI(EGL_OPENGL_ES_API))
    {
        g_error = "EGL OpenGL ES bind failed";
        return false;
    }
    const EGLint contextAttribs[] = {EGL_CONTEXT_MAJOR_VERSION, 3, EGL_CONTEXT_MINOR_VERSION, 0, EGL_NONE};
    g_context = eglCreateContext(g_display, config, EGL_NO_CONTEXT, contextAttribs);
    if (g_context == EGL_NO_CONTEXT ||
        !eglMakeCurrent(g_display, g_surface, g_surface, g_context))
    {
        g_error = "EGL context failed";
        return false;
    }
    if (!gladLoadCustomLoader(reinterpret_cast<GLADloadfunc>(eglGetProcAddress)))
    {
        g_error = "OpenGL loader failed";
        return false;
    }
    g_renderContext = gpu::RenderContextGLImpl::MakeContext();
    if (!g_renderContext)
    {
        g_error = "Rive Renderer GL context failed";
        return false;
    }
    g_hostFactory = std::make_unique<HostFactory>(g_renderContext.get());
    return true;
}

bool resize_surface(uint32_t width, uint32_t height)
{
    if (g_surface != EGL_NO_SURFACE && g_surfaceWidth == width && g_surfaceHeight == height)
    {
        return eglMakeCurrent(g_display, g_surface, g_surface, g_context);
    }
    const EGLint configAttribs[] = {EGL_SURFACE_TYPE,
                                    EGL_PBUFFER_BIT,
                                    EGL_RENDERABLE_TYPE,
                                    EGL_OPENGL_ES3_BIT,
                                    EGL_COLOR_BUFFER_TYPE,
                                    EGL_RGB_BUFFER,
                                    EGL_RED_SIZE,
                                    8,
                                    EGL_GREEN_SIZE,
                                    8,
                                    EGL_BLUE_SIZE,
                                    8,
                                    EGL_ALPHA_SIZE,
                                    8,
                                    EGL_NONE};
    EGLConfig config;
    EGLint num = 0;
    if (!eglChooseConfig(g_display, configAttribs, &config, 1, &num) || num < 1)
    {
        g_error = "EGL config unavailable";
        return false;
    }
    const EGLint pbufferAttribs[] = {EGL_WIDTH,
                                     static_cast<EGLint>(width),
                                     EGL_HEIGHT,
                                     static_cast<EGLint>(height),
                                     EGL_NONE};
    EGLSurface surface = eglCreatePbufferSurface(g_display, config, pbufferAttribs);
    if (surface == EGL_NO_SURFACE ||
        !eglMakeCurrent(g_display, surface, surface, g_context))
    {
        g_error = "EGL pbuffer resize failed";
        return false;
    }
    if (g_surface != EGL_NO_SURFACE)
    {
        eglDestroySurface(g_display, g_surface);
    }
    g_surface = surface;
    g_surfaceWidth = width;
    g_surfaceHeight = height;
    glViewport(0, 0, static_cast<GLsizei>(width), static_cast<GLsizei>(height));
    return true;
}
} // namespace

extern "C" {

int rive_stack_runtime_available(void) { return 1; }

void* rive_stack_load_with_assets(
    const uint8_t* bytes,
    size_t len,
    const char* asset_dir,
    char* err,
    size_t err_len);

void* rive_stack_load(const uint8_t* bytes, size_t len, char* err, size_t err_len)
{
    return rive_stack_load_with_assets(bytes, len, nullptr, err, err_len);
}

void* rive_stack_load_with_assets(
    const uint8_t* bytes,
    size_t len,
    const char* asset_dir,
    char* err,
    size_t err_len)
{
    if (!bytes || len == 0)
    {
        set_error(err, err_len, "empty riv bytes");
        return nullptr;
    }
    static NoOpFactory fallbackFactory;
    Factory* factory = &fallbackFactory;
    if (ensure_gl() && g_hostFactory)
    {
        factory = g_hostFactory.get();
    }
    ImportResult result = ImportResult::success;
    rcp<FileAssetLoader> loader;
    if (asset_dir && asset_dir[0])
    {
        loader = make_rcp<DirectoryAssetLoader>(asset_dir);
    }
    auto file = File::import(
        Span<const uint8_t>(bytes, len),
        factory,
        &result,
        loader ? loader.get() : nullptr);
    if (!file || result != ImportResult::success)
    {
        set_error(err, err_len, "official runtime failed to import the file");
        return nullptr;
    }
    auto artboard = file->artboardDefault();
    if (!artboard)
    {
        set_error(err, err_len, "file has no default artboard");
        return nullptr;
    }
    auto* player = new Player();
    player->file = file;
    player->artboard = std::move(artboard);
    player->bytes.assign(bytes, bytes + len);
    player->loader = std::move(loader);
    attach_audio(player, AudioEngine::defaultSampleRate);
    bind_default_view_model(player);
    player->artboard->advance(0.0f);
    return player;
}

int rive_stack_select_artboard(void* raw, const char* name)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->file || !name || !name[0])
    {
        return 0;
    }
    auto artboard = player->file->artboardNamed(name);
    if (!artboard)
    {
        return 0;
    }
    player->animation.reset();
    player->machine.reset();
    player->holdPose = false;
    player->events.clear();
    player->artboard = std::move(artboard);
    attach_audio(player, player->audio ? player->audio->sampleRate() : AudioEngine::defaultSampleRate);
    bind_default_view_model(player);
    player->artboard->advance(0.0f);
    return 1;
}

void rive_stack_free(void* raw)
{
    delete static_cast<Player*>(raw);
}

size_t rive_stack_artboard_count(const void* raw)
{
    auto* player = static_cast<const Player*>(raw);
    return player && player->file ? player->file->artboardCount() : 0;
}

int rive_stack_artboard_name(const void* raw, size_t index, char* out, size_t out_len)
{
    auto* player = static_cast<const Player*>(raw);
    if (!player || !player->file || index >= player->file->artboardCount() || !out || out_len == 0)
    {
        return 0;
    }
    auto name = player->file->artboardNameAt(index);
    std::snprintf(out, out_len, "%s", name.c_str());
    return 1;
}

int rive_stack_artboard_size(const void* raw, float* width, float* height)
{
    auto* player = static_cast<const Player*>(raw);
    if (!player || !player->artboard || !width || !height)
    {
        return 0;
    }
    *width = player->artboard->width();
    *height = player->artboard->height();
    return 1;
}

int rive_stack_advance(void* raw, float seconds)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    File::deterministicMode = true;
    player->artboard->advance(seconds);
    return 1;
}

int rive_stack_seek(void* raw, float seconds)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    File::deterministicMode = true;
    player->holdPose = false;
    player->animation.reset();
    player->artboard->reset();
    bind_default_view_model(player);
    player->artboard->advance(0.0f);
    if (seconds > 0.0f)
    {
        player->artboard->advance(seconds);
    }
    return 1;
}

int rive_stack_apply_animation(void* raw, const char* name, float seconds)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    File::deterministicMode = true;
    player->artboard->reset();
    bind_default_view_model(player);
    player->artboard->advance(0.0f);
    std::unique_ptr<LinearAnimationInstance> animation;
    if (name && name[0])
    {
        for (size_t i = 0; i < player->artboard->animationCount(); ++i)
        {
            if (player->artboard->animationNameAt(i) == name)
            {
                animation = player->artboard->animationAt(i);
                break;
            }
        }
    }
    else if (player->artboard->animationCount() > 0)
    {
        animation = player->artboard->animationAt(0);
    }
    if (!animation)
    {
        return 0;
    }
    animation->time(seconds);
    animation->advanceAndApply(0.0f);
    player->animation = std::move(animation);
    player->holdPose = true;
    return 1;
}

int rive_stack_ensure_machine(Player* player)
{
    if (player->machine)
    {
        return 1;
    }
    if (!player->artboard || player->artboard->stateMachineCount() == 0)
    {
        return 0;
    }
    int index = player->artboard->defaultStateMachineIndex();
    player->machine = index >= 0 ? player->artboard->stateMachineAt(static_cast<size_t>(index))
                                 : player->artboard->stateMachineAt(0);
    if (!player->machine)
    {
        return 0;
    }
    player->machine->advanceAndApply(0.0f);
    bind_default_view_model(player);
    return 1;
}

static void note_focus(Player* player);

static int deliver_pointer(Player* player, int action, int pointerId, float x, float y)
{
    File::deterministicMode = true;
    player->hitName.clear();
    Vec2D point(x, y);
    HitResult result = HitResult::none;
    // The runtime adds an empty state machine when a file has none. That
    // machine has no listeners, so a listener miss is not a shape miss.
    if (rive_stack_ensure_machine(player))
    {
        if (action == 1)
        {
            result = player->machine->pointerDown(point, pointerId);
        }
        else if (action == 2)
        {
            result = player->machine->pointerUp(point, pointerId);
        }
        else if (action == 3)
        {
            player->machine->pointerCancel(point, pointerId);
        }
        else
        {
            result = player->machine->pointerMove(point, 0.0f, pointerId);
        }
        // Listener events reported by the pointer are applied, then cleared,
        // at the start of the next advance. Capture them first.
        harvest_events(player);
        player->machine->advanceAndApply(0.0f);
        harvest_events(player);
        note_focus(player);
    }
    player->artboard->advance(0.0f);
    HitInfo info;
    int32_t left = static_cast<int32_t>(std::floor(point.x));
    int32_t top = static_cast<int32_t>(std::floor(point.y));
    info.area = {left, top, left + 1, top + 1};
    if (Core* hit = player->artboard->hitTest(&info, Mat2D()))
    {
        result = HitResult::hit;
        if (hit->is<Component>())
        {
            player->hitName = hit->as<Component>()->name();
        }
    }
    player->holdPose = true;
    return result == HitResult::none ? 1 : 2;
}

int rive_stack_pointer(void* raw, int action, float x, float y)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    return deliver_pointer(player, action, 0, x, y);
}

int rive_stack_touch(void* raw, int action, int pointer_id, float x, float y)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    return deliver_pointer(player, action, pointer_id, x, y);
}

int rive_stack_hit_name(const void* raw, char* out, size_t out_len)
{
    auto* player = static_cast<const Player*>(raw);
    if (!player || !out || out_len == 0)
    {
        return 0;
    }
    std::snprintf(out, out_len, "%s", player->hitName.c_str());
    return 1;
}

static void note_focus(Player* player)
{
    if (!player->machine)
    {
        return;
    }
    FocusManager* manager = player->machine->focusManager();
    if (manager && manager->primaryFocus() != nullptr)
    {
        player->sawFocus = true;
        player->focusCleared = false;
    }
    else if (player->sawFocus)
    {
        player->focusCleared = true;
    }
}

static void focus_if_needed(Player* player)
{
    if (!player->machine || player->focusCleared)
    {
        return;
    }
    FocusManager* manager = player->machine->focusManager();
    if (manager && manager->primaryFocus() == nullptr)
    {
        player->machine->focusNext();
    }
    note_focus(player);
}

static rive::Key parse_key(int key)
{
    return static_cast<rive::Key>(static_cast<uint16_t>(key));
}

int rive_stack_key(void* raw, int key, int modifiers, int pressed)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    File::deterministicMode = true;
    if (!rive_stack_ensure_machine(player))
    {
        return 0;
    }
    rive::Key parsed = parse_key(key);
    if (parsed != rive::Key::tab)
    {
        focus_if_needed(player);
    }
    player->keys.key(
        *player->machine,
        parsed,
        static_cast<rive::KeyModifiers>(static_cast<uint8_t>(modifiers)),
        pressed != 0,
        false);
    harvest_events(player);
    player->machine->advanceAndApply(0.0f);
    harvest_events(player);
    note_focus(player);
    player->holdPose = true;
    return 1;
}

int rive_stack_gamepad_connect(void* raw, int device)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !rive_stack_ensure_machine(player))
    {
        return 0;
    }
    focus_if_needed(player);
    GamepadSnapshot snapshot;
    snapshot.deviceId = device;
    snapshot.buttonValues.assign(32, 0.0f);
    snapshot.axes.assign(16, 0.0f);
    snapshot.mapping = GamepadMappingKind::standard;
    bool needsAdvance = false;
    GamepadInputResult result = player->machine->gamepadConnected(snapshot, &needsAdvance);
    player->machine->advanceAndApply(0.0f);
    note_focus(player);
    player->holdPose = true;
    return result == GamepadInputResult::success ? 1 : 0;
}

int rive_stack_gamepad_change(void* raw, int device, int kind, int index, float value)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !rive_stack_ensure_machine(player))
    {
        return 0;
    }
    focus_if_needed(player);
    GamepadInputChange change;
    change.kind = kind == 1 ? GamepadInputChangeKind::axis : GamepadInputChangeKind::button;
    change.index = static_cast<uint8_t>(index);
    change.value = value;
    bool needsAdvance = false;
    GamepadInputResult result = player->machine->gamepadInputChanged(device, Span<const GamepadInputChange>(&change, 1), &needsAdvance);
    player->machine->advanceAndApply(0.0f);
    note_focus(player);
    player->holdPose = true;
    return result == GamepadInputResult::success ? 1 : 0;
}

int rive_stack_gamepad_disconnect(void* raw, int device)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !rive_stack_ensure_machine(player))
    {
        return 0;
    }
    bool needsAdvance = false;
    GamepadInputResult result = player->machine->gamepadDisconnected(device, &needsAdvance);
    player->machine->advanceAndApply(0.0f);
    player->holdPose = true;
    return result == GamepadInputResult::success ? 1 : 0;
}

int rive_stack_advance_scene(void* raw, float seconds)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    File::deterministicMode = true;
    if (rive_stack_ensure_machine(player))
    {
        player->machine->advanceAndApply(seconds);
        harvest_events(player);
    }
    else if (player->animation)
    {
        player->animation->advanceAndApply(seconds);
    }
    else
    {
        player->artboard->advance(seconds);
    }
    player->holdPose = true;
    return 1;
}

int rive_stack_draw_rgba_fit(void* raw,
                             uint32_t width,
                             uint32_t height,
                             uint32_t seed,
                             float time,
                             uint32_t fit,
                             uint8_t* pixels,
                             char* err,
                             size_t err_len);

int rive_stack_draw_rgba(void* raw,
                         uint32_t width,
                         uint32_t height,
                         uint32_t seed,
                         float time,
                         uint8_t* pixels,
                         char* err,
                         size_t err_len)
{
    return rive_stack_draw_rgba_fit(raw, width, height, seed, time, 1, pixels, err, err_len);
}

int rive_stack_draw_rgba_fit(void* raw,
                             uint32_t width,
                             uint32_t height,
                             uint32_t seed,
                             float time,
                             uint32_t fit,
                             uint8_t* pixels,
                             char* err,
                             size_t err_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !pixels || width == 0 || height == 0)
    {
        set_error(err, err_len, "invalid draw request");
        return 0;
    }
    File::deterministicMode = true;
    File::deterministicSeed = static_cast<int>(seed);
    if (!ensure_gl())
    {
        set_error(err, err_len, g_error);
        return 0;
    }
    if (!resize_surface(width, height))
    {
        set_error(err, err_len, g_error);
        return 0;
    }

    if (!player->artboard)
    {
        set_error(err, err_len, "file has no default artboard");
        return 0;
    }
    if (!player->holdPose)
    {
        player->artboard->reset();
        bind_default_view_model(player);
        player->artboard->advance(0.0f);
        if (time > 0.0f)
        {
            player->artboard->advance(time);
        }
    }
    if (fit == 7)
    {
        player->artboard->width(static_cast<float>(width));
        player->artboard->height(static_cast<float>(height));
        player->artboard->advance(0.0f);
    }
    auto* artboard = player->artboard.get();

    GLuint tex = 0;
    glGenTextures(1, &tex);
    glBindTexture(GL_TEXTURE_2D, tex);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    glTexStorage2D(GL_TEXTURE_2D, 1, GL_RGBA8, width, height);
    {
        auto target = make_rcp<gpu::TextureRenderTargetGL>(width, height);
        target->setTargetTexture(tex);

        gpu::RenderContext::FrameDescriptor frame;
        frame.renderTargetWidth = width;
        frame.renderTargetHeight = height;
        frame.loadAction = gpu::LoadAction::clear;
        frame.clearColor = 0xff1d1d1d;
        frame.msaaSampleCount = 1;
        g_renderContext->releaseResources();
        g_frame = frame;
        g_frameTarget = target.get();
        g_renderContext->beginFrame(frame);
        g_frameOpen = true;

        RiveRenderer renderer(g_renderContext.get());
        g_liveRenderer = &renderer;
        renderer.save();
        AABB artboardBounds(0, 0, artboard->width(), artboard->height());
        AABB frameBounds(0, 0, static_cast<float>(width), static_cast<float>(height));
        Fit drawFit = Fit::contain;
        switch (fit)
        {
            case 0: drawFit = Fit::fill; break;
            case 2: drawFit = Fit::cover; break;
            case 3: drawFit = Fit::fitWidth; break;
            case 4: drawFit = Fit::fitHeight; break;
            case 5: drawFit = Fit::none; break;
            case 6: drawFit = Fit::scaleDown; break;
            case 7: drawFit = Fit::layout; break;
            default: drawFit = Fit::contain; break;
        }
        renderer.transform(
            computeAlignment(drawFit, Alignment::center, frameBounds, artboardBounds));
        artboard->draw(&renderer);
        renderer.restore();
        g_liveRenderer = nullptr;

        if (g_frameOpen)
        {
            g_renderContext->flush({.renderTarget = target.get()});
            g_frameOpen = false;
        }
        g_frameTarget = nullptr;
        g_compositeRenderer.reset();
        glFinish();
        target->bindDestinationFramebuffer(GL_READ_FRAMEBUFFER);
        glReadPixels(0, 0, width, height, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
        glBindFramebuffer(GL_READ_FRAMEBUFFER, 0);
    }
    glDeleteTextures(1, &tex);
    // Texture rows are bottom-up. Flip into the top-down PNG buffer.
    const size_t stride = static_cast<size_t>(width) * 4;
    std::vector<uint8_t> row(stride);
    for (uint32_t y = 0; y < height / 2; ++y)
    {
        uint8_t* top = pixels + static_cast<size_t>(y) * stride;
        uint8_t* bottom = pixels + static_cast<size_t>(height - 1 - y) * stride;
        std::memcpy(row.data(), top, stride);
        std::memcpy(top, bottom, stride);
        std::memcpy(bottom, row.data(), stride);
    }
    return 1;
}

int rive_stack_event_count(void* raw)
{
    auto* player = static_cast<Player*>(raw);
    harvest_events(player);
    return player ? static_cast<int>(player->events.size()) : 0;
}

int rive_stack_event_name(void* raw, int index, char* out, size_t out_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || index < 0 || static_cast<size_t>(index) >= player->events.size() || !out || out_len == 0)
    {
        return 0;
    }
    std::snprintf(out, out_len, "%s", player->events[static_cast<size_t>(index)].c_str());
    return 1;
}

int rive_stack_render_audio(
    void* raw,
    const char* animation,
    float time,
    float duration,
    uint32_t sample_rate,
    float* samples,
    uint32_t max_frames,
    uint32_t* out_frames,
    uint32_t* out_channels,
    uint32_t* out_rate,
    float* out_duration,
    char* err,
    size_t err_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !samples || !out_frames || !out_channels || !out_rate)
    {
        set_error(err, err_len, "invalid render-audio request");
        return 0;
    }
    File::deterministicMode = true;
    uint32_t rate = sample_rate == 0 ? 48000 : sample_rate;
    attach_audio(player, rate);
    if (!player->audio)
    {
        set_error(err, err_len, "audio engine failed to start");
        return 0;
    }
    player->animation.reset();
    player->machine.reset();
    player->artboard->reset();
    bind_default_view_model(player);
    player->artboard->advance(0.0f);
    attach_audio(player, rate);

    std::unique_ptr<LinearAnimationInstance> animation_instance;
    if (animation && animation[0])
    {
        for (size_t i = 0; i < player->artboard->animationCount(); ++i)
        {
            if (player->artboard->animationNameAt(i) == animation)
            {
                animation_instance = player->artboard->animationAt(i);
                break;
            }
        }
        if (!animation_instance)
        {
            set_error(err, err_len, "animation was not found");
            return 0;
        }
        if (time > 0.0f)
        {
            animation_instance->advanceAndApply(time);
        }
        else
        {
            animation_instance->advanceAndApply(0.0f);
        }
    }
    else if (rive_stack_ensure_machine(player))
    {
        if (time > 0.0f)
        {
            player->machine->advanceAndApply(time);
        }
    }

    float capture = duration;
    if (capture < 0.0f)
    {
        if (animation_instance)
        {
            capture = animation_instance->durationSeconds();
        }
        else
        {
            capture = 1.0f;
        }
    }
    if (capture < 0.0f)
    {
        capture = 0.0f;
    }
    uint32_t channels = player->audio->channels();
    uint32_t engine_rate = player->audio->sampleRate();
    uint32_t frames = static_cast<uint32_t>(std::llround(static_cast<double>(capture) * engine_rate));
    if (frames > max_frames)
    {
        frames = max_frames;
    }
    uint32_t written = 0;
    while (written < frames)
    {
        uint32_t block = std::min<uint32_t>(128, frames - written);
        float dt = static_cast<float>(block) / static_cast<float>(engine_rate);
        if (animation_instance)
        {
            animation_instance->advanceAndApply(dt);
            player->artboard->advance(0.0f);
        }
        else if (player->machine)
        {
            player->machine->advanceAndApply(dt);
            harvest_events(player);
        }
        else
        {
            player->artboard->advance(dt);
        }
        uint64_t frames_read = 0;
        if (!player->audio->readAudioFrames(samples + written * channels, block, &frames_read))
        {
            set_error(err, err_len, "audio engine failed to mix frames");
            return 0;
        }
        if (frames_read < block)
        {
            std::fill(samples + (written + frames_read) * channels,
                      samples + (written + block) * channels,
                      0.0f);
        }
        written += block;
    }
    player->animation = std::move(animation_instance);
    player->holdPose = true;
    *out_frames = frames;
    *out_channels = channels;
    *out_rate = engine_rate;
    if (out_duration)
    {
        *out_duration = capture;
    }
    return 1;
}

static const char* role_name(uint32_t role)
{
    switch (static_cast<SemanticRole>(role))
    {
        case SemanticRole::button:
            return "button";
        case SemanticRole::link:
            return "link";
        case SemanticRole::checkbox:
            return "checkbox";
        case SemanticRole::switchControl:
            return "switchControl";
        case SemanticRole::slider:
            return "slider";
        case SemanticRole::textField:
            return "textField";
        case SemanticRole::text:
            return "text";
        case SemanticRole::image:
            return "image";
        case SemanticRole::group:
            return "group";
        case SemanticRole::list:
            return "list";
        case SemanticRole::listItem:
            return "listItem";
        case SemanticRole::tab:
            return "tab";
        case SemanticRole::tabList:
            return "tabList";
        case SemanticRole::dialog:
            return "dialog";
        case SemanticRole::alertDialog:
            return "alertDialog";
        case SemanticRole::radioGroup:
            return "radioGroup";
        case SemanticRole::radioButton:
            return "radioButton";
        case SemanticRole::none:
        default:
            return "none";
    }
}

static void json_escape(std::string& out, const std::string& value)
{
    out.push_back('"');
    for (unsigned char ch : value)
    {
        switch (ch)
        {
            case '"':
                out += "\\\"";
                break;
            case '\\':
                out += "\\\\";
                break;
            case '\n':
                out += "\\n";
                break;
            case '\r':
                out += "\\r";
                break;
            case '\t':
                out += "\\t";
                break;
            default:
                if (ch < 0x20)
                {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", ch);
                    out += buf;
                }
                else
                {
                    out.push_back(static_cast<char>(ch));
                }
        }
    }
    out.push_back('"');
}

int rive_stack_semantics(void* raw, float time, char* out, size_t out_len, size_t* needed)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    File::deterministicMode = true;
    // The Rust host probes with a null buffer, then copies. drainDiff consumes
    // the tree, so the copy must return the JSON built by the probe.
    const bool reuse = out != nullptr && out_len > 0 && !player->semanticsJson.empty();
    if (!reuse)
    {
    player->semanticsJson = "{\"root\":0,\"nodes\":[]}";
    if (rive_stack_ensure_machine(player))
    {
        player->machine->enableSemantics();
        if (time > 0.0f)
        {
            player->machine->advanceAndApply(time);
        }
        else
        {
            player->machine->advanceAndApply(0.0f);
        }
        player->artboard->advance(0.0f);
        if (SemanticManager* manager = player->machine->semanticManager())
        {
            manager->markDirty();
            SemanticsDiff diff = manager->drainDiff();
            uint32_t root = diff.rootId != 0 ? diff.rootId : manager->rootId();
            std::string json = "{\"root\":";
            json += std::to_string(root);
            json += ",\"nodes\":[";
            bool first = true;
            for (const SemanticsDiffNode& node : diff.added)
            {
                if (!first)
                {
                    json += ",";
                }
                first = false;
                uint32_t parent = node.parentId < 0 ? root : static_cast<uint32_t>(node.parentId);
                json += "{\"id\":";
                json += std::to_string(node.id);
                json += ",\"parentId\":";
                json += std::to_string(parent);
                json += ",\"role\":";
                json_escape(json, role_name(node.role));
                json += ",\"label\":";
                json_escape(json, node.label);
                json += ",\"value\":";
                json_escape(json, node.value);
                json += ",\"hint\":";
                json_escape(json, node.hint);
                json += ",\"headingLevel\":";
                json += std::to_string(node.headingLevel);
                json += ",\"traitFlags\":";
                json += std::to_string(node.traitFlags);
                json += ",\"stateFlags\":";
                json += std::to_string(node.stateFlags);
                json += ",\"minX\":";
                json += std::to_string(node.minX);
                json += ",\"minY\":";
                json += std::to_string(node.minY);
                json += ",\"maxX\":";
                json += std::to_string(node.maxX);
                json += ",\"maxY\":";
                json += std::to_string(node.maxY);
                json += ",\"children\":[";
                bool child_first = true;
                for (const SemanticsDiffNode& child : diff.added)
                {
                    uint32_t child_parent = child.parentId < 0 ? root : static_cast<uint32_t>(child.parentId);
                    if (child_parent != node.id)
                    {
                        continue;
                    }
                    if (!child_first)
                    {
                        json += ",";
                    }
                    child_first = false;
                    json += std::to_string(child.id);
                }
                json += "]}";
            }
            json += "]}";
            player->semanticsJson = std::move(json);
        }
    }
    }
    if (needed)
    {
        *needed = player->semanticsJson.size();
    }
    if (!out || out_len == 0)
    {
        return 2;
    }
    if (player->semanticsJson.size() + 1 > out_len)
    {
        return 2;
    }
    std::memcpy(out, player->semanticsJson.c_str(), player->semanticsJson.size() + 1);
    return 1;
}

int rive_stack_semantic_action(void* raw, int kind, int id)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !rive_stack_ensure_machine(player))
    {
        return 0;
    }
    File::deterministicMode = true;
    player->machine->enableSemantics();
    if (kind == 4)
    {
        player->machine->clearFocus();
    }
    else if (kind == 3)
    {
        if (SemanticManager* manager = player->machine->semanticManager())
        {
            manager->requestFocus(static_cast<uint32_t>(id));
        }
    }
    else
    {
        SemanticActionType action = SemanticActionType::tap;
        if (kind == 1)
        {
            action = SemanticActionType::increase;
        }
        else if (kind == 2)
        {
            action = SemanticActionType::decrease;
        }
        player->machine->fireSemanticAction(static_cast<uint32_t>(id), action);
    }
    harvest_events(player);
    player->machine->advanceAndApply(0.0f);
    harvest_events(player);
    player->holdPose = true;
    return 1;
}

const char* rive_stack_last_error(void) { return g_error.c_str(); }
}
