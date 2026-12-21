#include "rive/artboard.hpp"
#include "rive/file.hpp"
#include "rive/layout.hpp"
#include "rive/math/aabb.hpp"
#include "rive/renderer.hpp"
#include "utils/no_op_factory.hpp"
#include "utils/no_op_renderer.hpp"

#include <rive/renderer/gl/render_context_gl_impl.hpp>
#include <rive/renderer/gl/render_target_gl.hpp>
#include <rive/renderer/rive_renderer.hpp>

#include "glad_custom.h"

#include <EGL/egl.h>
#include <EGL/eglext.h>

#include <algorithm>
#include <cstdio>
#include <cstring>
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
    std::vector<uint8_t> bytes;
};

bool g_glReady = false;
EGLDisplay g_display = EGL_NO_DISPLAY;
EGLContext g_context = EGL_NO_CONTEXT;
EGLSurface g_surface = EGL_NO_SURFACE;
std::unique_ptr<gpu::RenderContext> g_renderContext;
uint32_t g_surfaceWidth = 0;
uint32_t g_surfaceHeight = 0;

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

void* rive_stack_load(const uint8_t* bytes, size_t len, char* err, size_t err_len)
{
    if (!bytes || len == 0)
    {
        set_error(err, err_len, "empty riv bytes");
        return nullptr;
    }
    static NoOpFactory fallbackFactory;
    Factory* factory = &fallbackFactory;
    if (ensure_gl() && g_renderContext)
    {
        factory = g_renderContext.get();
    }
    ImportResult result = ImportResult::success;
    auto file = File::import(Span<const uint8_t>(bytes, len), factory, &result);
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
    player->artboard->advance(0.0f);
    return player;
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
    player->artboard->reset();
    player->artboard->advance(0.0f);
    if (seconds > 0.0f)
    {
        player->artboard->advance(seconds);
    }
    return 1;
}

int rive_stack_draw_rgba(void* raw,
                         uint32_t width,
                         uint32_t height,
                         uint32_t seed,
                         float time,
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
    player->artboard->reset();
    player->artboard->advance(0.0f);
    if (time > 0.0f)
    {
        player->artboard->advance(time);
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
        g_renderContext->beginFrame(frame);

        RiveRenderer renderer(g_renderContext.get());
        renderer.save();
        AABB artboardBounds(0, 0, artboard->width(), artboard->height());
        AABB frameBounds(0, 0, static_cast<float>(width), static_cast<float>(height));
        renderer.transform(
            computeAlignment(Fit::contain, Alignment::center, frameBounds, artboardBounds));
        artboard->draw(&renderer);
        renderer.restore();

        g_renderContext->flush({.renderTarget = target.get()});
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

const char* rive_stack_last_error(void) { return g_error.c_str(); }
}
