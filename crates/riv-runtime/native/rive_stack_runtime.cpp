#include "rive/animation/linear_animation_instance.hpp"
#include "rive/animation/state_machine_instance.hpp"
#include "rive/artboard.hpp"
#include "rive/audio/audio_engine.hpp"
#include "rive/event.hpp"
#include "rive/input/focus_manager.hpp"
#include "rive/input/focusable.hpp"
#include "rive/input/gamepad_snapshot.hpp"
#include "rive/input/scene_keys.hpp"
#include "rive/assets/file_asset.hpp"
#include "rive/component.hpp"
#include "rive/file.hpp"
#include "rive/file_asset_loader.hpp"
#include "rive/viewmodel/viewmodel.hpp"
#include "rive/viewmodel/viewmodel_instance.hpp"
#include "rive/viewmodel/viewmodel_property.hpp"
#include "rive/viewmodel/viewmodel_instance_number.hpp"
#include "rive/viewmodel/viewmodel_instance_string.hpp"
#include "rive/viewmodel/viewmodel_instance_boolean.hpp"
#include "rive/viewmodel/viewmodel_instance_color.hpp"
#include "rive/viewmodel/viewmodel_instance_enum.hpp"
#include "rive/viewmodel/viewmodel_instance_trigger.hpp"
#include "rive/viewmodel/viewmodel_property_trigger.hpp"
#include "rive/viewmodel/viewmodel_instance_viewmodel.hpp"
#include "rive/viewmodel/viewmodel_instance_list.hpp"
#include "rive/viewmodel/viewmodel_instance_list_item.hpp"
#include "rive/viewmodel/viewmodel_instance_asset_image.hpp"
#include "rive/viewmodel/viewmodel_instance_asset_font.hpp"
#include "rive/viewmodel/viewmodel_instance_asset_blob.hpp"
#include "rive/viewmodel/viewmodel_instance_artboard.hpp"
#include "rive/viewmodel/runtime/viewmodel_instance_runtime.hpp"
#include "rive/semantic/semantic_manager.hpp"
#include "rive/semantic/semantic_node.hpp"
#include "rive/semantic/semantic_role.hpp"
#include "rive/semantic/semantic_snapshot.hpp"
#include "rive/animation/semantic_listener_group.hpp"
#include "rive/assets/image_asset.hpp"
#include "rive/hit_info.hpp"
#include "rive/layout.hpp"
#include "rive/math/aabb.hpp"
#include "rive/renderer.hpp"
#include "rive/scene.hpp"
#include "rive/span.hpp"
#include "rive/simple_array.hpp"
#include "utils/no_op_factory.hpp"
#include "utils/no_op_renderer.hpp"

#include "rive/assets/script_asset.hpp"
#include "rive/assets/shader_asset.hpp"
#include "rive/bitmap_cache.hpp"
#include "rive/layer_mask.hpp"
#include "rive/layout/n_slicer.hpp"
#include "rive/nested_artboard.hpp"
#include "rive/shapes/mesh.hpp"
#include "rive/shapes/paint/paint_image.hpp"

#include <rive/renderer/cmd/deferred_canvas_host.hpp>
#include <rive/renderer/cmd/deferred_host.hpp>
#include <rive/renderer/gl/render_context_gl_impl.hpp>
#include <rive/renderer/gl/render_target_gl.hpp>
#include <rive/renderer/render_canvas.hpp>
#include <rive/renderer/rive_renderer.hpp>

#include "glad_custom.h"

#include <EGL/egl.h>
#include <EGL/eglext.h>

#include <algorithm>
#include <cctype>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <memory>
#include <sstream>
#include <string>
#include <unordered_map>
#include <unordered_set>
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

// Matches riv_runtime::GpuCanvas.
enum GpuCanvas : int
{
    kGpuCanvasNotNeeded = 0,
    kGpuCanvasOn = 1,
    kGpuCanvasDisabled = 2,
    kGpuCanvasNoDevice = 3,
};

struct Player
{
    // Declared first so both outlive everything the file records through them.
    std::unique_ptr<cmd::DeferredSession> session;
    std::unique_ptr<cmd::DeferredInlineHost> recorder;
    GpuCanvas gpuCanvas = kGpuCanvasNotNeeded;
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
    rcp<ViewModelInstance> boundInstance;
    std::string boundViewModel;
    std::string boundInstanceName;
    std::string json;
    SceneKeys keys;
    bool holdClearRelease = false;
    int clearKey = 0;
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

static void ensure_missing_triggers(ViewModelInstance* instance)
{
    if (!instance || !instance->viewModel())
    {
        return;
    }
    uint32_t property_id = 0;
    for (ViewModelProperty* property : instance->viewModel()->properties())
    {
        ViewModelInstanceValue* value = property ? instance->propertyValue(property->name()) : nullptr;
        if (property && !value && property->is<ViewModelPropertyTrigger>())
        {
            auto* trigger = new ViewModelInstanceTrigger();
            trigger->viewModelProperty(property);
            trigger->viewModelPropertyId(property_id);
            instance->addValue(trigger);
            value = trigger;
        }
        if (value && value->is<ViewModelInstanceViewModel>())
        {
            auto nested = value->as<ViewModelInstanceViewModel>()->referenceViewModelInstance();
            ensure_missing_triggers(nested.get());
        }
        else if (value && value->is<ViewModelInstanceList>())
        {
            for (auto& item : value->as<ViewModelInstanceList>()->listItems())
            {
                if (item)
                {
                    ensure_missing_triggers(item->viewModelInstance().get());
                }
            }
        }
        ++property_id;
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
    auto instance = player->boundInstance;
    if (!instance)
    {
        instance = player->file->createDefaultViewModelInstance(player->artboard.get());
        player->boundInstance = instance;
        if (instance)
        {
            player->boundInstanceName = instance->name();
            if (instance->viewModel())
            {
                player->boundViewModel = instance->viewModel()->name();
            }
        }
        else
        {
            player->boundInstanceName.clear();
            player->boundViewModel.clear();
        }
    }
    if (!instance)
    {
        return;
    }
    ensure_missing_triggers(instance.get());
    player->artboard->bindViewModelInstance(instance);
    if (player->machine)
    {
        player->machine->bindViewModelInstance(instance);
    }
}

static std::string json_escape(const std::string& value)
{
    std::string out;
    out.reserve(value.size());
    for (unsigned char ch : value)
    {
        switch (ch)
        {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (ch < 0x20)
                {
                    char buf[8];
                    std::snprintf(buf, sizeof(buf), "\\u%04x", ch);
                    out += buf;
                }
                else
                {
                    out += static_cast<char>(ch);
                }
                break;
        }
    }
    return out;
}

static std::string color_hex(int value)
{
    char buf[9];
    std::snprintf(buf, sizeof(buf), "%08X", static_cast<unsigned int>(value));
    return buf;
}

static const char* semantic_role_name(uint32_t role)
{
    switch (static_cast<SemanticRole>(role))
    {
        case SemanticRole::button: return "button";
        case SemanticRole::link: return "link";
        case SemanticRole::checkbox: return "checkbox";
        case SemanticRole::switchControl: return "switchControl";
        case SemanticRole::slider: return "slider";
        case SemanticRole::textField: return "textField";
        case SemanticRole::text: return "text";
        case SemanticRole::image: return "image";
        case SemanticRole::group: return "group";
        case SemanticRole::list: return "list";
        case SemanticRole::listItem: return "listItem";
        case SemanticRole::tab: return "tab";
        case SemanticRole::tabList: return "tabList";
        case SemanticRole::dialog: return "dialog";
        case SemanticRole::alertDialog: return "alertDialog";
        case SemanticRole::radioGroup: return "radioGroup";
        case SemanticRole::radioButton: return "radioButton";
        default: return "none";
    }
}

static void append_json_value(std::ostringstream& out, ViewModelInstance* instance, const std::string& path);

static void append_dump_entry(
    std::ostringstream& out,
    bool& first,
    const std::string& path,
    const char* type,
    const std::string& value_json)
{
    if (!first)
    {
        out << ",";
    }
    first = false;
    out << "{\"path\":\"" << json_escape(path) << "\",\"type\":\"" << type << "\",\"value\":" << value_json << "}";
}

static void dump_instance_values(
    std::ostringstream& out,
    bool& first,
    ViewModelInstance* instance,
    const std::string& prefix)
{
    if (!instance || !instance->viewModel())
    {
        return;
    }
    for (ViewModelProperty* property : instance->viewModel()->properties())
    {
        if (!property)
        {
            continue;
        }
        std::string path = prefix.empty() ? property->name() : prefix + "/" + property->name();
        ViewModelInstanceValue* value = instance->propertyValue(property->name());
        if (!value)
        {
            continue;
        }
        if (value->is<ViewModelInstanceNumber>())
        {
            std::ostringstream number;
            number << value->as<ViewModelInstanceNumber>()->propertyValue();
            append_dump_entry(out, first, path, "number", number.str());
        }
        else if (value->is<ViewModelInstanceString>())
        {
            append_dump_entry(
                out,
                first,
                path,
                "string",
                "\"" + json_escape(value->as<ViewModelInstanceString>()->propertyValue()) + "\"");
        }
        else if (value->is<ViewModelInstanceBoolean>())
        {
            append_dump_entry(
                out,
                first,
                path,
                "boolean",
                value->as<ViewModelInstanceBoolean>()->propertyValue() ? "true" : "false");
        }
        else if (value->is<ViewModelInstanceColor>())
        {
            append_dump_entry(
                out,
                first,
                path,
                "color",
                "\"" + color_hex(value->as<ViewModelInstanceColor>()->propertyValue()) + "\"");
        }
        else if (value->is<ViewModelInstanceEnum>())
        {
            ViewModelInstanceRuntime runtime(ref_rcp(instance));
            std::string enum_value;
            if (auto* runtime_enum = runtime.propertyEnum(property->name()))
            {
                enum_value = runtime_enum->value();
            }
            append_dump_entry(out, first, path, "enum", "\"" + json_escape(enum_value) + "\"");
        }
        else if (value->is<ViewModelInstanceTrigger>())
        {
            append_dump_entry(
                out,
                first,
                path,
                "trigger",
                value->as<ViewModelInstanceTrigger>()->propertyValue() == 0 ? "false" : "true");
        }
        else if (value->is<ViewModelInstanceViewModel>())
        {
            auto nested = value->as<ViewModelInstanceViewModel>()->referenceViewModelInstance();
            std::string nested_name;
            if (nested && nested->viewModel())
            {
                nested_name = nested->viewModel()->name();
            }
            append_dump_entry(out, first, path, "viewModel", "\"" + json_escape(nested_name) + "\"");
            dump_instance_values(out, first, nested.get(), path);
        }
        else if (value->is<ViewModelInstanceList>())
        {
            auto* list = value->as<ViewModelInstanceList>();
            std::ostringstream items;
            items << "[";
            bool item_first = true;
            uint32_t index = 0;
            for (auto& item : list->listItems())
            {
                if (!item)
                {
                    ++index;
                    continue;
                }
                auto nested = item->viewModelInstance();
                std::string nested_name;
                if (nested && nested->viewModel())
                {
                    nested_name = nested->viewModel()->name();
                }
                if (!item_first)
                {
                    items << ",";
                }
                item_first = false;
                items << "{\"path\":\"" << json_escape(path + "/" + std::to_string(index))
                      << "\",\"type\":\"viewModel\",\"value\":\"" << json_escape(nested_name) << "\"}";
                ++index;
            }
            items << "]";
            append_dump_entry(out, first, path, "list", items.str());
            index = 0;
            for (auto& item : list->listItems())
            {
                if (item)
                {
                    dump_instance_values(out, first, item->viewModelInstance().get(), path + "/" + std::to_string(index));
                }
                ++index;
            }
        }
        else if (value->is<ViewModelInstanceAssetImage>())
        {
            auto asset = value->as<ViewModelInstanceAssetImage>()->asset();
            append_dump_entry(
                out,
                first,
                path,
                "image",
                "\"" + json_escape(asset ? asset->name() : "") + "\"");
        }
        else if (value->is<ViewModelInstanceAssetFont>())
        {
            auto asset = value->as<ViewModelInstanceAssetFont>()->asset();
            append_dump_entry(
                out,
                first,
                path,
                "font",
                "\"" + json_escape(asset ? asset->name() : "") + "\"");
        }
        else if (value->is<ViewModelInstanceAssetBlob>())
        {
            auto asset = value->as<ViewModelInstanceAssetBlob>()->asset();
            append_dump_entry(
                out,
                first,
                path,
                "blob",
                "\"" + json_escape(asset ? asset->name() : "") + "\"");
        }
        else if (value->is<ViewModelInstanceArtboard>())
        {
            auto artboard = value->as<ViewModelInstanceArtboard>()->asset();
            std::string name;
            if (artboard && artboard->source())
            {
                name = artboard->source()->name();
            }
            append_dump_entry(out, first, path, "artboard", "\"" + json_escape(name) + "\"");
        }
    }
}

static ViewModelInstance* resolve_path_instance(ViewModelInstance* instance, const std::string& path, std::string& leaf)
{
    leaf = path;
    if (!instance)
    {
        return nullptr;
    }
    ViewModelInstance* current = instance;
    size_t start = 0;
    while (true)
    {
        size_t slash = path.find('/', start);
        if (slash == std::string::npos)
        {
            leaf = path.substr(start);
            return current;
        }
        std::string segment = path.substr(start, slash - start);
        ViewModelInstanceValue* value = current->propertyValue(segment);
        if (!value)
        {
            bool numeric = !segment.empty() && std::all_of(segment.begin(), segment.end(), ::isdigit);
            if (numeric)
            {
                // List index is resolved from the previous property; handled below.
            }
            return nullptr;
        }
        if (value->is<ViewModelInstanceViewModel>())
        {
            auto nested = value->as<ViewModelInstanceViewModel>()->referenceViewModelInstance();
            current = nested.get();
        }
        else if (value->is<ViewModelInstanceList>())
        {
            start = slash + 1;
            size_t next = path.find('/', start);
            std::string index_text = next == std::string::npos ? path.substr(start) : path.substr(start, next - start);
            int index = std::atoi(index_text.c_str());
            auto item = value->as<ViewModelInstanceList>()->item(static_cast<uint32_t>(index));
            if (!item)
            {
                return nullptr;
            }
            current = item->viewModelInstance().get();
            if (next == std::string::npos)
            {
                leaf.clear();
                return current;
            }
            slash = next;
        }
        else
        {
            return nullptr;
        }
        if (!current)
        {
            return nullptr;
        }
        start = slash + 1;
    }
}

static bool apply_data_fire(ViewModelInstance* instance, const std::string& path)
{
    std::string leaf;
    ViewModelInstance* target = resolve_path_instance(instance, path, leaf);
    if (!target || leaf.empty())
    {
        return false;
    }
    ViewModelInstanceValue* value = target->propertyValue(leaf);
    if (!value || !value->is<ViewModelInstanceTrigger>())
    {
        return false;
    }
    value->as<ViewModelInstanceTrigger>()->trigger();
    return true;
}

static bool apply_data_set(ViewModelInstance* instance, const std::string& path, const std::string& raw)
{
    std::string leaf;
    ViewModelInstance* target = resolve_path_instance(instance, path, leaf);
    if (!target || leaf.empty())
    {
        return false;
    }
    ViewModelInstanceValue* value = target->propertyValue(leaf);
    if (!value)
    {
        return false;
    }
    if (value->is<ViewModelInstanceNumber>())
    {
        value->as<ViewModelInstanceNumber>()->propertyValue(std::strtof(raw.c_str(), nullptr));
        return true;
    }
    if (value->is<ViewModelInstanceBoolean>())
    {
        value->as<ViewModelInstanceBoolean>()->propertyValue(raw == "true" || raw == "1");
        return true;
    }
    if (value->is<ViewModelInstanceString>())
    {
        value->as<ViewModelInstanceString>()->propertyValue(raw);
        return true;
    }
    if (value->is<ViewModelInstanceColor>())
    {
        unsigned int parsed = 0;
        std::sscanf(raw.c_str(), "%x", &parsed);
        value->as<ViewModelInstanceColor>()->propertyValue(static_cast<int>(parsed));
        return true;
    }
    if (value->is<ViewModelInstanceEnum>())
    {
        return value->as<ViewModelInstanceEnum>()->value(raw);
    }
    if (value->is<ViewModelInstanceTrigger>())
    {
        value->as<ViewModelInstanceTrigger>()->propertyValue(
            value->as<ViewModelInstanceTrigger>()->propertyValue() + 1);
        return true;
    }
    return false;
}

static int rive_stack_ensure_machine(Player* player)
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

static void apply_scene_time(Player* player, float time)
{
    File::deterministicMode = true;
    player->holdPose = false;
    player->animation.reset();
    player->artboard->reset();
    bind_default_view_model(player);
    player->artboard->advance(0.0f);
    if (rive_stack_ensure_machine(player))
    {
        if (time > 0.0f)
        {
            player->machine->advanceAndApply(time);
        }
    }
    else if (time > 0.0f)
    {
        player->artboard->advance(time);
    }
    player->holdPose = true;
}

static void collect_semantic_node(
    SemanticManager* manager,
    SemanticNode* node,
    uint32_t root,
    std::vector<SemanticNode*>& ordered)
{
    if (!manager || !node)
    {
        return;
    }
    if (node->id() != root || !node->isBoundaryNode())
    {
        ordered.push_back(node);
    }
    for (const auto& child : node->children())
    {
        collect_semantic_node(manager, child.get(), root, ordered);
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
    HostFactory(gpu::RenderContext* context, bool offscreen) : m_context(context), m_offscreen(offscreen) {}

    cmd::DeferredCanvasHost* canvasContentHost() override { return m_offscreen ? &m_host : nullptr; }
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
    bool m_offscreen;
    ImmediateCanvasHost m_host;
};

std::unique_ptr<HostFactory> g_hostFactory;
// For enable_gpu_canvas = false: artboard features draw without their offscreen canvases.
std::unique_ptr<HostFactory> g_onscreenFactory;

class ScreenSink final : public cmd::HostFrameSink
{
public:
    ScreenSink(const gpu::RenderContext::FrameDescriptor& frame, bool replayOre)
        : cmd::HostFrameSink(true, frame.clearColor, 0, replayOre), m_frame(frame)
    {
        m_screenMode.msaaSampleCount = frame.msaaSampleCount;
    }

    gpu::RenderContext* renderContext() override { return g_renderContext.get(); }

    Renderer* beginScreen(uint64_t, bool clear, uint32_t color) override
    {
        auto frame = m_frame;
        frame.loadAction = clear ? gpu::LoadAction::clear : gpu::LoadAction::preserveRenderTarget;
        frame.clearColor = color;
        g_renderContext->beginFrame(frame);
        m_renderer = std::make_unique<RiveRenderer>(g_renderContext.get());
        return m_renderer.get();
    }

private:
    gpu::RenderContext::FrameDescriptor m_frame;
    std::unique_ptr<RiveRenderer> m_renderer;
};

// Luau keeps each method name a script calls as a whole entry in the bytecode's
// string table, behind its length byte.
bool calls_canvas_api(Span<uint8_t> bytecode)
{
    for (const std::string& entry : {std::string("\x06" "canvas"), std::string("\x09" "gpuCanvas")})
    {
        if (std::search(bytecode.begin(), bytecode.end(), entry.begin(), entry.end()) != bytecode.end())
        {
            return true;
        }
    }
    return false;
}

bool needs_gpu_canvas(const File& file)
{
    for (const auto& asset : file.assets())
    {
        if (asset->is<ShaderAsset>() ||
            (asset->is<ScriptAsset>() && calls_canvas_api(asset->as<ScriptAsset>()->moduleBytecode())))
        {
            return true;
        }
    }
    for (size_t i = 0; i < file.artboardCount(); ++i)
    {
        Artboard* artboard = file.artboard(i);
        if (!artboard)
        {
            continue;
        }
        for (Core* object : artboard->objects())
        {
            if (!object)
            {
                continue;
            }
            if (object->is<BitmapCache>() || object->is<LayerMask>() ||
                (object->is<PaintImage>() && object->as<PaintImage>()->sourceArtboard() != nullptr))
            {
                return true;
            }
            if (object->is<Mesh>() || object->is<NSlicer>())
            {
                auto* parent = object->as<Component>()->parent();
                if (parent && parent->is<NestedArtboard>())
                {
                    return true;
                }
            }
        }
    }
    return false;
}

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
    g_hostFactory = std::make_unique<HostFactory>(g_renderContext.get(), true);
    g_onscreenFactory = std::make_unique<HostFactory>(g_renderContext.get(), false);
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
    int allow_gpu_canvas,
    char* err,
    size_t err_len);

void* rive_stack_load(const uint8_t* bytes, size_t len, char* err, size_t err_len)
{
    return rive_stack_load_with_assets(bytes, len, nullptr, 1, err, err_len);
}

int rive_stack_gpu_canvas(const void* raw)
{
    auto* player = static_cast<const Player*>(raw);
    return player ? player->gpuCanvas : kGpuCanvasNotNeeded;
}

void* rive_stack_load_with_assets(
    const uint8_t* bytes,
    size_t len,
    const char* asset_dir,
    int allow_gpu_canvas,
    char* err,
    size_t err_len)
{
    // The runtime printf()s script output and errors; the host's stdout carries JSON.
    stdout = stderr;
    if (!bytes || len == 0)
    {
        set_error(err, err_len, "empty riv bytes");
        return nullptr;
    }
    static NoOpFactory fallbackFactory;
    const bool gl = ensure_gl();
    ImportResult result = ImportResult::success;
    rcp<FileAssetLoader> loader;
    if (asset_dir && asset_dir[0])
    {
        loader = make_rcp<DirectoryAssetLoader>(asset_dir);
    }
    auto import_with = [&](Factory* factory) {
        return File::import(Span<const uint8_t>(bytes, len), factory, &result, loader ? loader.get() : nullptr);
    };
    std::unique_ptr<cmd::DeferredSession> session;
    GpuCanvas gpu_canvas = kGpuCanvasNotNeeded;
    auto file = import_with(gl ? static_cast<Factory*>(g_hostFactory.get()) : &fallbackFactory);
    if (file && result == ImportResult::success && needs_gpu_canvas(*file))
    {
        ore::Context* ore = gl ? g_renderContext->ore() : nullptr;
        if (!allow_gpu_canvas)
        {
            gpu_canvas = kGpuCanvasDisabled;
            if (gl)
            {
                file = import_with(g_onscreenFactory.get());
            }
        }
        else if (ore == nullptr)
        {
            gpu_canvas = kGpuCanvasNoDevice;
        }
        else
        {
            // Layer masks and script canvases only work through a recording session.
            gpu_canvas = kGpuCanvasOn;
            session = std::make_unique<cmd::DeferredSession>(ore::ReplayCaps::from(*ore));
            session->bindRenderContext(g_renderContext.get());
            file = import_with(session.get());
        }
    }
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
    player->gpuCanvas = gpu_canvas;
    if (session)
    {
        player->recorder = std::make_unique<cmd::DeferredInlineHost>();
        player->recorder->bindSession(session.get());
        player->session = std::move(session);
    }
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
    player->boundInstance = nullptr;
    player->boundViewModel.clear();
    player->boundInstanceName.clear();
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

int rive_stack_pointer(void* raw, int action, float x, float y)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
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
            result = player->machine->pointerDown(point);
        }
        else if (action == 2)
        {
            result = player->machine->pointerUp(point);
        }
        else
        {
            result = player->machine->pointerMove(point);
        }
        // Listener events reported by the pointer are applied, then cleared,
        // at the start of the next advance. Capture them first.
        harvest_events(player);
        player->machine->advanceAndApply(0.0f);
        harvest_events(player);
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

static bool primary_focused(Player* player)
{
    if (!player->machine)
    {
        return false;
    }
    FocusManager* manager = player->machine->focusManager();
    return manager && manager->primaryFocus() != nullptr;
}

static void focus_if_needed(Player* player)
{
    if (!player->machine)
    {
        return;
    }
    FocusManager* manager = player->machine->focusManager();
    if (manager && manager->primaryFocus() == nullptr)
    {
        player->machine->focusNext();
    }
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
    bool down = pressed != 0;
    // Phase 3 focuses the first focusable node when nothing is focused. Tab
    // moves focus itself. The release of the key that cleared focus stays
    // clear so FocusActionClear is not undone before the next input line.
    bool releaseHoldsClear = !down && player->holdClearRelease && player->clearKey == key;
    if (parsed != rive::Key::tab && !releaseHoldsClear)
    {
        focus_if_needed(player);
    }
    if (down)
    {
        player->holdClearRelease = false;
    }
    bool focusedBefore = primary_focused(player);
    player->keys.key(
        *player->machine,
        parsed,
        static_cast<rive::KeyModifiers>(static_cast<uint8_t>(modifiers)),
        down,
        false);
    harvest_events(player);
    player->machine->advanceAndApply(0.0f);
    harvest_events(player);
    if (down && focusedBefore && !primary_focused(player))
    {
        player->holdClearRelease = true;
        player->clearKey = key;
    }
    if (!down && player->holdClearRelease && player->clearKey == key)
    {
        player->holdClearRelease = false;
    }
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
    focus_if_needed(player);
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

        auto draw = [&](Renderer& renderer) {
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
        };
        auto flush = [&]() { g_renderContext->flush({.renderTarget = target.get()}); };

        if (player->recorder)
        {
            player->recorder->beginRecord(true, frame.clearColor);
            draw(*player->recorder->screenRenderer());
            ScreenSink sink(frame, player->recorder->replayOre());
            player->recorder->replayInline(sink, flush);
            if (!sink.began())
            {
                sink.beginScreenFrame(0);
                flush();
            }
        }
        else
        {
            g_frame = frame;
            g_frameTarget = target.get();
            g_renderContext->beginFrame(frame);
            g_frameOpen = true;

            RiveRenderer renderer(g_renderContext.get());
            g_liveRenderer = &renderer;
            draw(renderer);
            g_liveRenderer = nullptr;

            if (g_frameOpen)
            {
                flush();
                g_frameOpen = false;
            }
            g_frameTarget = nullptr;
            g_compositeRenderer.reset();
        }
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

int rive_stack_bind_instance(void* raw, const char* instance, char* err, size_t err_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->file || !player->artboard)
    {
        set_error(err, err_len, "player is not loaded");
        return 0;
    }
    player->boundInstance = nullptr;
    player->boundViewModel.clear();
    player->boundInstanceName.clear();
    auto fallback = player->file->createDefaultViewModelInstance(player->artboard.get());
    ViewModel* viewModel = fallback ? fallback->viewModel() : nullptr;
    if (!viewModel)
    {
        if (instance && instance[0])
        {
            set_error(err, err_len, "view model was not found");
            return 0;
        }
        return 1;
    }
    if (instance && instance[0])
    {
        auto named = viewModel->createFromInstance(instance);
        if (!named)
        {
            set_error(err, err_len, std::string("instance ") + instance + " was not found");
            return 0;
        }
        player->boundInstance = named;
        player->boundInstanceName = instance;
    }
    else
    {
        player->boundInstance = fallback;
        player->boundInstanceName = fallback->name();
    }
    player->boundViewModel = viewModel->name();
    bind_default_view_model(player);
    return 1;
}

int rive_stack_data_dump(void* raw, float time, char* err, size_t err_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        set_error(err, err_len, "player is not loaded");
        return 0;
    }
    bind_default_view_model(player);
    apply_scene_time(player, time);
    bind_default_view_model(player);
    std::ostringstream out;
    out << "{\"artboard\":\"" << json_escape(player->artboard->name()) << "\",";
    out << "\"viewModel\":\"" << json_escape(player->boundViewModel) << "\",";
    out << "\"instance\":\"" << json_escape(player->boundInstanceName) << "\",";
    out << "\"time\":" << time << ",\"values\":[";
    bool first = true;
    dump_instance_values(out, first, player->boundInstance.get(), "");
    out << "]}";
    player->json = out.str();
    return 1;
}

int rive_stack_data_set(void* raw, const char* path, const char* value, char* err, size_t err_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !path)
    {
        set_error(err, err_len, "data set needs a path");
        return 0;
    }
    bind_default_view_model(player);
    if (!player->boundInstance || !apply_data_set(player->boundInstance.get(), path, value ? value : ""))
    {
        set_error(err, err_len, std::string("could not set ") + path);
        return 0;
    }
    if (player->machine)
    {
        player->machine->advanceAndApply(0.0f);
    }
    player->artboard->advance(0.0f);
    player->holdPose = true;
    return 1;
}

int rive_stack_data_fire(void* raw, const char* path, char* err, size_t err_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !path)
    {
        set_error(err, err_len, "data fire needs a path");
        return 0;
    }
    bind_default_view_model(player);
    if (!player->boundInstance || !apply_data_fire(player->boundInstance.get(), path))
    {
        set_error(err, err_len, std::string("could not fire trigger ") + path);
        return 0;
    }
    if (player->machine)
    {
        player->machine->advanceAndApply(0.0f);
    }
    player->artboard->advance(0.0f);
    player->holdPose = true;
    return 1;
}

int rive_stack_semantics(void* raw, float time, char* err, size_t err_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        set_error(err, err_len, "player is not loaded");
        return 0;
    }
    apply_scene_time(player, time);
    if (!rive_stack_ensure_machine(player))
    {
        player->json = std::string("{\"artboard\":\"") + json_escape(player->artboard->name()) +
                       "\",\"time\":" + std::to_string(time) + ",\"root\":0,\"nodes\":[]}";
        return 1;
    }
    player->machine->enableSemantics();
    player->machine->advanceAndApply(0.0f);
    SemanticManager* manager = player->machine->semanticManager();
    SemanticsDiff diff;
    if (manager)
    {
        diff = manager->drainDiff();
    }
    uint32_t root = manager ? manager->rootId() : 0;
    if (root == 0)
    {
        root = diff.rootId;
    }
    std::ostringstream out;
    out << "{\"artboard\":\"" << json_escape(player->artboard->name()) << "\",";
    out << "\"time\":" << time << ",";
    out << "\"root\":" << root << ",\"nodes\":[";
    bool first = true;
    if (manager)
    {
        std::vector<SemanticsDiffNode> nodes = diff.added;
        if (nodes.empty() && root != 0)
        {
            if (SemanticNode* root_node = manager->nodeById(root))
            {
                std::vector<SemanticNode*> ordered;
                collect_semantic_node(manager, root_node, root, ordered);
                for (SemanticNode* node : ordered)
                {
                    if (!manager->isInTree(node))
                    {
                        continue;
                    }
                    SemanticsDiffNode entry;
                    entry.id = node->id();
                    entry.role = node->role();
                    entry.label = node->label();
                    entry.value = node->value();
                    entry.hint = node->hint();
                    entry.stateFlags = node->stateFlags();
                    entry.traitFlags = node->traitFlags();
                    entry.headingLevel = node->headingLevel();
                    AABB bounds = node->bounds();
                    entry.minX = bounds.minX;
                    entry.minY = bounds.minY;
                    entry.maxX = bounds.maxX;
                    entry.maxY = bounds.maxY;
                    entry.parentId = node->parent() ? static_cast<int32_t>(node->parent()->id()) : -1;
                    nodes.push_back(entry);
                }
            }
        }
        std::unordered_set<uint32_t> visible;
        for (const auto& node : nodes)
        {
            visible.insert(node.id);
        }
        std::unordered_map<uint32_t, std::vector<uint32_t>> children;
        for (const auto& node : nodes)
        {
            if (node.parentId >= 0 && visible.count(static_cast<uint32_t>(node.parentId)))
            {
                children[static_cast<uint32_t>(node.parentId)].push_back(node.id);
            }
        }
        for (const auto& node : nodes)
        {
            if (!first)
            {
                out << ",";
            }
            first = false;
            uint32_t parent = node.parentId < 0 ? 0 : static_cast<uint32_t>(node.parentId);
            out << "{\"id\":" << node.id << ",\"parentId\":" << parent << ",\"role\":\""
                << semantic_role_name(node.role) << "\",\"label\":\"" << json_escape(node.label)
                << "\",\"value\":\"" << json_escape(node.value) << "\",\"hint\":\"" << json_escape(node.hint)
                << "\",\"headingLevel\":" << node.headingLevel << ",\"traitFlags\":" << node.traitFlags
                << ",\"stateFlags\":" << node.stateFlags << ",\"minX\":" << node.minX << ",\"minY\":" << node.minY
                << ",\"maxX\":" << node.maxX << ",\"maxY\":" << node.maxY << ",\"children\":[";
            bool child_first = true;
            for (uint32_t child_id : children[node.id])
            {
                if (!child_first)
                {
                    out << ",";
                }
                child_first = false;
                out << child_id;
            }
            out << "]}";
        }
    }
    out << "]}";
    player->json = out.str();
    player->holdPose = true;
    return 1;
}

size_t rive_stack_json_len(void* raw)
{
    auto* player = static_cast<Player*>(raw);
    return player ? player->json.size() : 0;
}

int rive_stack_json_copy(void* raw, char* out, size_t out_len)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !out || out_len == 0)
    {
        return 0;
    }
    std::snprintf(out, out_len, "%s", player->json.c_str());
    return 1;
}

int rive_stack_touch(void* raw, int action, int id, float x, float y)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard)
    {
        return 0;
    }
    File::deterministicMode = true;
    player->hitName.clear();
    Vec2D point(x, y);
    HitResult result = HitResult::none;
    if (rive_stack_ensure_machine(player))
    {
        if (action == 1)
        {
            result = player->machine->pointerDown(point, id);
        }
        else if (action == 2)
        {
            result = player->machine->pointerUp(point, id);
        }
        else if (action == 3)
        {
            player->machine->pointerCancel(point, id);
        }
        else
        {
            result = player->machine->pointerMove(point, 0, id);
        }
        harvest_events(player);
        player->machine->advanceAndApply(0.0f);
        harvest_events(player);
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

int rive_stack_semantic_action(void* raw, int action, uint32_t id)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !rive_stack_ensure_machine(player))
    {
        return 0;
    }
    player->machine->enableSemantics();
    player->machine->advanceAndApply(0.0f);
    SemanticManager* manager = player->machine->semanticManager();
    if (!manager)
    {
        g_error = "semantic tree is not available";
        return 0;
    }
    manager->drainDiff();
    SemanticNode* node = manager->nodeById(id);
    if (!node || !manager->isInTree(node))
    {
        g_error = "semantic node is not in the tree";
        return 0;
    }
    SemanticActionType type = SemanticActionType::tap;
    if (action == 1)
    {
        type = SemanticActionType::increase;
    }
    else if (action == 2)
    {
        type = SemanticActionType::decrease;
    }
    player->machine->fireSemanticAction(id, type);
    player->machine->advanceAndApply(0.0f);
    player->holdPose = true;
    return 1;
}

int rive_stack_semantic_focus(void* raw, uint32_t id)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !rive_stack_ensure_machine(player))
    {
        return 0;
    }
    player->machine->enableSemantics();
    if (SemanticManager* manager = player->machine->semanticManager())
    {
        manager->drainDiff();
        manager->requestFocus(id);
    }
    player->machine->advanceAndApply(0.0f);
    player->holdPose = true;
    return 1;
}

int rive_stack_semantic_clear(void* raw)
{
    auto* player = static_cast<Player*>(raw);
    if (!player || !player->artboard || !rive_stack_ensure_machine(player))
    {
        return 0;
    }
    player->machine->clearFocus();
    player->machine->advanceAndApply(0.0f);
    player->holdPose = true;
    return 1;
}

const char* rive_stack_last_error(void) { return g_error.c_str(); }
}
