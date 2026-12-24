#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

extern "C" {

static const char* g_error = "MIT runtime is not linked in this build";

int rive_stack_runtime_available(void) { return 0; }

int rive_stack_gpu_canvas(const void*) { return 0; }

void* rive_stack_load(const uint8_t*, size_t, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return nullptr;
}

void* rive_stack_load_with_assets(const uint8_t*, size_t, const char*, int, char* err, size_t err_len)
{
    return rive_stack_load(nullptr, 0, err, err_len);
}

int rive_stack_select_artboard(void*, const char*) { return 0; }
int rive_stack_hit_name(const void*, char*, size_t) { return 0; }

void rive_stack_free(void*) {}
size_t rive_stack_artboard_count(const void*) { return 0; }
int rive_stack_artboard_name(const void*, size_t, char*, size_t) { return 0; }
int rive_stack_artboard_size(const void*, float*, float*) { return 0; }
int rive_stack_advance(void*, float) { return 0; }
int rive_stack_seek(void*, float) { return 0; }
int rive_stack_apply_animation(void*, const char*, float) { return 0; }
int rive_stack_pointer(void*, int, float, float) { return 0; }
int rive_stack_key(void*, int, int, int) { return 0; }
int rive_stack_gamepad_connect(void*, int) { return 0; }
int rive_stack_gamepad_change(void*, int, int, int, float) { return 0; }
int rive_stack_gamepad_disconnect(void*, int) { return 0; }
int rive_stack_advance_scene(void*, float) { return 0; }
int rive_stack_event_count(void*) { return 0; }
int rive_stack_event_name(void*, int, char*, size_t) { return 0; }
int rive_stack_render_audio(
    void*,
    const char*,
    float,
    float,
    uint32_t,
    float*,
    uint32_t,
    uint32_t*,
    uint32_t*,
    uint32_t*,
    float*,
    char* err,
    size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
int rive_stack_draw_rgba(void*, uint32_t, uint32_t, uint32_t, float, uint8_t*, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
int rive_stack_draw_rgba_fit(void*, uint32_t, uint32_t, uint32_t, float, uint32_t, uint8_t*, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
int rive_stack_bind_instance(void*, const char*, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
int rive_stack_data_dump(void*, float, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
int rive_stack_data_set(void*, const char*, const char*, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
int rive_stack_data_fire(void*, const char*, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
int rive_stack_semantics(void*, float, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
size_t rive_stack_json_len(void*) { return 0; }
int rive_stack_json_copy(void*, char*, size_t) { return 0; }
int rive_stack_touch(void*, int, int, float, float) { return 0; }
int rive_stack_semantic_action(void*, int, uint32_t) { return 0; }
int rive_stack_semantic_focus(void*, uint32_t) { return 0; }
int rive_stack_semantic_clear(void*) { return 0; }
const char* rive_stack_last_error(void) { return g_error; }
}
