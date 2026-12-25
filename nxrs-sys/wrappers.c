#include "nxrs_wrappers.h"
#include <stdio.h>

void nxrs_pad_initialize_default(PadState *pad) {
    padInitializeDefault(pad);
}

void nxrs_pad_initialize_any(PadState *pad) {
    padInitializeAny(pad);
}

bool nxrs_pad_is_handheld(const PadState *pad) {
    return padIsHandheld(pad);
}

bool nxrs_pad_is_npad_active(const PadState *pad, HidNpadIdType id) {
    return padIsNpadActive(pad, id);
}

u32 nxrs_pad_get_style_set(const PadState *pad) {
    return padGetStyleSet(pad);
}

bool nxrs_pad_is_connected(const PadState *pad) {
    return padIsConnected(pad);
}

u64 nxrs_pad_get_buttons(const PadState *pad) {
    return padGetButtons(pad);
}

u64 nxrs_pad_get_buttons_down(const PadState *pad) {
    return padGetButtonsDown(pad);
}

u64 nxrs_pad_get_buttons_up(const PadState *pad) {
    return padGetButtonsUp(pad);
}

HidAnalogStickState nxrs_pad_get_stick_pos(const PadState *pad, unsigned index) {
    return padGetStickPos(pad, index);
}

void nxrs_pad_repeater_initialize(PadRepeater *repeater, u16 delay, u16 repeat) {
    padRepeaterInitialize(repeater, delay, repeat);
}

u64 nxrs_pad_repeater_get_buttons(const PadRepeater *repeater) {
    return padRepeaterGetButtons(repeater);
}

size_t nxrs_console_write(const char *buf, size_t len) {
    return fwrite(buf, 1, len, stdout);
}

/* libnx links newlib directly without crti.o when this crate drives rust-lld.
   These weak callbacks fill the slots that crti.o normally provides. */
__attribute__((weak)) void _init(void) {}
__attribute__((weak)) void _fini(void) {}
