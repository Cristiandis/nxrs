#pragma once

#include <switch.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Wrapper for the libnx static inline function padInitializeDefault.
void nxrs_pad_initialize_default(PadState *pad);

/// Wrapper for the libnx static inline function padInitializeAny.
void nxrs_pad_initialize_any(PadState *pad);

/// Wrapper for the libnx static inline function padIsHandheld.
bool nxrs_pad_is_handheld(const PadState *pad);

/// Wrapper for the libnx static inline function padIsNpadActive.
bool nxrs_pad_is_npad_active(const PadState *pad, HidNpadIdType id);

/// Wrapper for the libnx static inline function padGetStyleSet.
u32 nxrs_pad_get_style_set(const PadState *pad);

/// Wrapper for the libnx static inline function padIsConnected.
bool nxrs_pad_is_connected(const PadState *pad);

/// Wrapper for the libnx static inline function padGetButtons.
u64 nxrs_pad_get_buttons(const PadState *pad);

/// Wrapper for the libnx static inline function padGetButtonsDown.
u64 nxrs_pad_get_buttons_down(const PadState *pad);

/// Wrapper for the libnx static inline function padGetButtonsUp.
u64 nxrs_pad_get_buttons_up(const PadState *pad);

/// Wrapper for the libnx static inline function padGetStickPos.
HidAnalogStickState nxrs_pad_get_stick_pos(const PadState *pad, unsigned index);

/// Wrapper for the libnx static inline function padRepeaterInitialize.
void nxrs_pad_repeater_initialize(PadRepeater *repeater, u16 delay, u16 repeat);

/// Wrapper for the libnx static inline function padRepeaterGetButtons.
u64 nxrs_pad_repeater_get_buttons(const PadRepeater *repeater);

/// Writes bytes to the libnx console through newlib stdout.
/// Returns the number of bytes written.
size_t nxrs_console_write(const char *buf, size_t len);

#ifdef __cplusplus
}
#endif
