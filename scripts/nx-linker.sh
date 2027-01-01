#!/bin/bash
# Linker driver for Nintendo Switch homebrew. It adds the devkitA64 toolchain
# and libnx specs to the Rust linker invocation.
set -eu

DEVKITPRO="${DEVKITPRO:-/opt/devkitpro}"
GCC="$DEVKITPRO/devkitA64/bin/aarch64-none-elf-gcc"

args=()
std=
for arg in "$@"; do
    case "$arg" in
        # Rust's bare-metal target requests LLD and a non-PIE link, but libnx
        # needs the devkitA64 linker and a PIE binary.
        -fuse-ld=*|-no-pie) ;;
        # The libc crate asks for these. They are at the end of the command,
        # because libnx must come before newlib.
        -lc|-lm) ;;
        # Only the `--std` target asks for this.
        *__emutls_get_address) std=1; args+=("$arg") ;;
        *) args+=("$arg") ;;
    esac
done

link=("$GCC" \
    -specs="$DEVKITPRO/libnx/switch.specs" \
    -march=armv8-a+crc+crypto \
    -mtune=cortex-a57 \
    -mtp=soft \
    -u _start \
    -L"$DEVKITPRO/libnx/lib" \
    -L"$DEVKITPRO/devkitA64/aarch64-none-elf/lib" \
    "${args[@]}" \
    -Wl,--start-group -lnx -lc -lm -lsysbase -lgcc -Wl,--end-group)

if [ -z "$std" ]; then
    exec "${link[@]}"
fi

# Mesa's NVK driver has its own copy of the Rust standard library. The two
# copies share one name, `rust_eh_personality`, which nothing uses because
# panics do not unwind. Allow that duplicate, but no other.
if errors=$(LC_ALL=C "${link[@]}" 2>&1); then
    printf '%s' "$errors" >&2
    exit 0
fi
twice=$(grep -o "multiple definition of [^;]*" <<<"$errors" | sort -u || true)
if [[ "$twice" == "multiple definition of "?rust_eh_personality? ]]; then
    exec "${link[@]}" -Wl,-z,muldefs
fi
printf '%s\n' "$errors" >&2
exit 1
