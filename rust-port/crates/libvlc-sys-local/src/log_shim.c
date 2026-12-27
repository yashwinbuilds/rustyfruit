#include <stdarg.h>
#include <stddef.h>

/* Directly import MSVCRT's _vsnprintf so this object links cleanly with rustc's MSVCRT GNU target
 * without pulling in UCRT __stdio_common_vsprintf symbols. */
extern int _vsnprintf(char *buffer, size_t count, const char *format, va_list argptr);

typedef void (*rustplay_log_sink_t)(void *data, int level, const void *ctx, const char *msg);

/* First field of the Rust context struct passed as `data` must be `rustplay_log_sink_t sink`. */
typedef struct rustplay_log_header {
    rustplay_log_sink_t sink;
} rustplay_log_header;

typedef struct libvlc_instance_t libvlc_instance_t;
typedef void (*libvlc_log_cb_opaque)(void *data, int level, const void *ctx, const char *fmt, va_list args);
extern void libvlc_log_set(libvlc_instance_t *p_instance, libvlc_log_cb_opaque cb, void *data);

static void rustplay_log_trampoline(void *data, int level, const void *ctx, const char *fmt, va_list args) {
    char buf[2048];
    int n;
    const rustplay_log_header *hdr;

    if (!data || !fmt) {
        return;
    }

    hdr = (const rustplay_log_header *)data;
    if (!hdr->sink) {
        return;
    }

    n = _vsnprintf(buf, sizeof(buf) - 1, fmt, args);
    if (n < 0 || (size_t)n >= sizeof(buf)) {
        buf[sizeof(buf) - 1] = '\0';
    } else {
        buf[n] = '\0';
    }

    hdr->sink(data, level, ctx, buf);
}

void rustplay_install_log_cb(libvlc_instance_t *p_instance, void *data) {
    libvlc_log_set(p_instance, rustplay_log_trampoline, data);
}
