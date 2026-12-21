#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

extern "C" {

static const char* g_error = "MIT runtime is not linked in this build";

int rive_stack_runtime_available(void) { return 0; }

void* rive_stack_load(const uint8_t*, size_t, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return nullptr;
}

void rive_stack_free(void*) {}
size_t rive_stack_artboard_count(const void*) { return 0; }
int rive_stack_artboard_name(const void*, size_t, char*, size_t) { return 0; }
int rive_stack_artboard_size(const void*, float*, float*) { return 0; }
int rive_stack_advance(void*, float) { return 0; }
int rive_stack_seek(void*, float) { return 0; }
int rive_stack_draw_rgba(void*, uint32_t, uint32_t, uint32_t, float, uint8_t*, char* err, size_t err_len)
{
    if (err && err_len)
    {
        snprintf(err, err_len, "%s", g_error);
    }
    return 0;
}
const char* rive_stack_last_error(void) { return g_error; }
}
