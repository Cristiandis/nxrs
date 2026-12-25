#!/bin/bash
# Linker driver for Nintendo Switch homebrew. It adds the devkitA64 toolchain
# and libnx specs to the Rust linker invocation.
set -eu

DEVKITPRO="${DEVKITPRO:-/opt/devkitpro}"
GCC="$DEVKITPRO/devkitA64/bin/aarch64-none-elf-gcc"

args=()
for arg in "$@"; do
    case "$arg" in
        # Rust's bare-metal target requests LLD and a non-PIE link, but libnx
        # needs the devkitA64 linker and a PIE binary.
        -fuse-ld=*|-no-pie) ;;
        *) args+=("$arg") ;;
    esac
done

exec "$GCC" \
    -specs="$DEVKITPRO/libnx/switch.specs" \
    -march=armv8-a+crc+crypto \
    -mtune=cortex-a57 \
    -mtp=soft \
    -u _start \
    -L"$DEVKITPRO/libnx/lib" \
    -L"$DEVKITPRO/devkitA64/aarch64-none-elf/lib" \
    "${args[@]}" \
    -Wl,--start-group -lnx -lc -lm -lsysbase -lgcc -Wl,--end-group
