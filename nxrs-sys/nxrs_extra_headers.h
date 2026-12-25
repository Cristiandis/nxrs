#pragma once

/* libnx headers not included by <switch.h>, plus the ones that switch.h
   comments out on purpose (the socket services). Including all of them gives
   the bindings every declaration that libnx ships. */

/* Needed before <switch.h> so the DTLS socket declaration is visible. */
#include <sys/socket.h>

#include <switch.h>

#include <switch/services/bsd.h>
#include <switch/services/sfdnsres.h>
#include <switch/services/htcs.h>
#include <switch/audio/audio.h>
#include <switch/arm/thread_context.h>
#include <switch/display/types.h>
#include <switch/nvidia/types.h>
#include <switch/services/btdrv_ids.h>
#include <switch/services/btdrv_types.h>
#include <switch/services/btm_types.h>
#include <switch/services/ncm_types.h>
