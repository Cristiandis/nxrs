/* C functions that the Rust standard library needs and devkitPro lacks.

   Only programs built with `cargo nxrs --std` link this file. The functions
   are weak, so a program or a newer newlib can bring its own. */

#define _GNU_SOURCE
#include <switch.h>
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <malloc.h>
#include <netdb.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <pthread.h>
#include <semaphore.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/iosupport.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/statvfs.h>
#include <sys/types.h>
#include <unistd.h>

#define WEAK __attribute__((weak))

/* `cargo nxrs --std` gives the Rust `libc` crate a fixed copy of these
   layouts (tools/cargo-nxrs/switch-std/libc_newlib.rs). If one of these checks
   fails, devkitPro has changed and that file must change too. */
#define CHECK(what, value) _Static_assert((what) == (value), #what " has changed")
CHECK(sizeof(struct stat), 104);
CHECK(offsetof(struct stat, st_mode), 4);
CHECK(offsetof(struct stat, st_size), 16);
CHECK(offsetof(struct stat, st_mtim), 40);
CHECK(offsetof(struct stat, st_blocks), 80);
CHECK(sizeof(struct dirent), 260);
CHECK(offsetof(struct dirent, d_type), 2);
CHECK(offsetof(struct dirent, d_name), 3);
CHECK(sizeof(struct statvfs), 80);
CHECK(sizeof(struct timespec), 16);
CHECK(sizeof(struct timeval), 16);
CHECK(sizeof(fd_set), 8);
CHECK(sizeof(sem_t), 12);
CHECK(sizeof(pthread_t), 8);
CHECK(sizeof(pthread_attr_t), 24);
CHECK(sizeof(pthread_mutex_t), 12);
CHECK(sizeof(pthread_mutexattr_t), 4);
CHECK(sizeof(pthread_cond_t), 16);
CHECK(sizeof(pthread_condattr_t), 8);
CHECK(sizeof(pthread_rwlock_t), 16);
CHECK(sizeof(struct pollfd), 8);
CHECK(offsetof(struct sockaddr, sa_family), 1);
CHECK(sizeof(struct sockaddr_in), 16);
CHECK(sizeof(struct sockaddr_in6), 28);
CHECK(sizeof(struct sockaddr_storage), 128);
CHECK(sizeof(struct msghdr), 48);
CHECK(offsetof(struct addrinfo, ai_addr), 32);
CHECK(O_CREAT, 0x200);
CHECK(O_TRUNC, 0x400);
CHECK(O_CLOEXEC, 0x40000);
CHECK(AF_INET6, 28);
CHECK(SO_ERROR, 0x1007);
CHECK(TCP_NODELAY, 1);
CHECK(MSG_DONTWAIT, 0x80);
CHECK(MSG_NOSIGNAL, 0x20000);
CHECK((unsigned)FIONBIO, 0x8004667eu);
CHECK(POLLOUT, 4);
CHECK(CLOCK_MONOTONIC, 4);
CHECK(EAGAIN, 11);
CHECK(EINPROGRESS, 119);
CHECK(ETIMEDOUT, 116);

/* Memory */

WEAK int posix_memalign(void **out, size_t align, size_t size) {
    if (align < sizeof(void *) || (align & (align - 1)) != 0)
        return EINVAL;
    void *block = memalign(align, size);
    if (block == NULL)
        return ENOMEM;
    *out = block;
    return 0;
}

/* Files */

typedef ssize_t (*Transfer)(int fd, void *data, size_t size);

static ssize_t transfer_all(Transfer transfer, int fd, const struct iovec *iov, int count) {
    if (count < 0 || (count > 0 && iov == NULL)) {
        errno = EINVAL;
        return -1;
    }
    ssize_t total = 0;
    for (int i = 0; i < count; i++) {
        if (iov[i].iov_len == 0)
            continue;
        ssize_t done = transfer(fd, iov[i].iov_base, iov[i].iov_len);
        if (done < 0)
            return total > 0 ? total : -1;
        total += done;
        if ((size_t)done < iov[i].iov_len)
            break;
    }
    return total;
}

static ssize_t write_part(int fd, void *data, size_t size) {
    return write(fd, data, size);
}

WEAK ssize_t readv(int fd, const struct iovec *iov, int count) {
    return transfer_all(read, fd, iov, count);
}

WEAK ssize_t writev(int fd, const struct iovec *iov, int count) {
    return transfer_all(write_part, fd, iov, count);
}

/* The SD card has no permissions, and libnx fails every `fchmod`. That would
   break `std::fs::copy`, which gives the new file the permissions of the old
   one. This lets a call pass that changes nothing. The linker sends calls of
   `fchmod` here, because of `--wrap=fchmod` in the target file. */
int __wrap_fchmod(int fd, mode_t mode) {
    struct stat info;
    if (fstat(fd, &info) != 0)
        return -1;
    if (((info.st_mode ^ mode) & 0777) == 0)
        return 0;
    errno = ENOSYS;
    return -1;
}

/* libsysbase cannot read at an offset, so these move the file position and
   put it back. The lock keeps them apart from each other, but not from a
   plain read or write on the same file in another thread. */
static Mutex position_lock;

static ssize_t transfer_at(Transfer transfer, int fd, void *data, size_t size, off_t offset) {
    mutexLock(&position_lock);
    ssize_t done = -1;
    off_t before = lseek(fd, 0, SEEK_CUR);
    if (before >= 0 && lseek(fd, offset, SEEK_SET) >= 0) {
        done = transfer(fd, data, size);
        int error = errno;
        if (lseek(fd, before, SEEK_SET) < 0 && done >= 0)
            done = -1;
        else
            errno = error;
    }
    mutexUnlock(&position_lock);
    return done;
}

WEAK ssize_t pread(int fd, void *data, size_t size, off_t offset) {
    return transfer_at(read, fd, data, size, offset);
}

WEAK ssize_t pwrite(int fd, const void *data, size_t size, off_t offset) {
    return transfer_at(write_part, fd, (void *)data, size, offset);
}

/* System */

WEAK long sysconf(int name) {
    switch (name) {
    case _SC_PAGESIZE:
        return 0x1000;
    case _SC_NPROCESSORS_CONF:
    case _SC_NPROCESSORS_ONLN: {
        u64 cores = 0;
        if (R_FAILED(svcGetInfo(&cores, InfoType_CoreMask, CUR_PROCESS_HANDLE, 0)) || cores == 0)
            return 1;
        return __builtin_popcountll(cores);
    }
    default:
        errno = EINVAL;
        return -1;
    }
}

WEAK ssize_t getrandom(void *data, size_t size, unsigned flags) {
    (void)flags;
    randomGet(data, size);
    return size;
}

/* Calls that Horizon has nothing for. They fail with ENOSYS, which `std`
   reports as `ErrorKind::Unsupported`. */

static int unsupported(void) {
    errno = ENOSYS;
    return -1;
}

WEAK int chown(const char *path, uid_t user, gid_t group) {
    return unsupported();
}

WEAK int lchown(const char *path, uid_t user, gid_t group) {
    return unsupported();
}

WEAK int fchown(int fd, uid_t user, gid_t group) {
    return unsupported();
}

WEAK int chroot(const char *path) {
    return unsupported();
}

WEAK int mkfifo(const char *path, mode_t mode) {
    return unsupported();
}

WEAK int pipe(int fds[2]) {
    return unsupported();
}

WEAK pid_t getppid(void) {
    return 0;
}

/* Threads

   Dropping a `JoinHandle` detaches the thread. libnx leaves this function out,
   so the stack would never be freed. A thread cannot free its own stack, so
   this frees the finished ones each time another thread is detached. */

typedef struct Detached {
    struct Detached *next;
    struct __pthread_t *thread; /* starts with a libnx Thread */
} Detached;

static Mutex detached_lock;
static Detached *detached;

WEAK int __syscall_thread_detach(struct __pthread_t *thread) {
    Detached *entry = malloc(sizeof(Detached));
    if (entry == NULL)
        return ENOMEM;
    entry->thread = thread;

    mutexLock(&detached_lock);
    entry->next = detached;
    detached = entry;
    for (Detached **link = &detached; *link != NULL;) {
        Detached *at = *link;
        if (R_SUCCEEDED(waitSingleHandle(((Thread *)at->thread)->handle, 0))) {
            *link = at->next;
            __syscall_thread_join(at->thread);
            free(at);
        } else {
            link = &at->next;
        }
    }
    mutexUnlock(&detached_lock);
    return 0;
}

/* Thread-local variables

   The compiler calls `__emutls_get_address` for every `thread_local!`. The
   version in libgcc does not work with Rust here: libnx runs the destructors
   of a thread in slot order, and libgcc takes its slot first. It would free
   the variables before Rust drops their values. This version takes the last
   slot, so the memory goes away after everything else. */

typedef struct {
    size_t size;
    size_t align;
    size_t index; /* 0 until first use, then the place in Variables plus 1 */
    const void *initial; /* NULL for zeros */
} Variable;

typedef struct {
    size_t count;
    void *values[];
} Variables;

static Mutex variable_lock;
static size_t variable_count;
static s32 variable_slot = -1;

/* libnx does not export this number. More slots than this only means that the
   slot is not the last one. */
#define MAX_SLOTS 32

static void free_variables(void *raw) {
    Variables *all = raw;
    for (size_t i = 0; i < all->count; i++)
        free(all->values[i]);
    free(all);
}

/* Runs before main, while there is only one thread. */
__attribute__((constructor)) static void take_last_slot(void) {
    if (variable_slot >= 0)
        return;
    s32 slots[MAX_SLOTS];
    int count = 0;
    while (count < MAX_SLOTS) {
        s32 slot = threadTlsAlloc(free_variables);
        if (slot < 0)
            break;
        slots[count++] = slot;
    }
    if (count == 0)
        abort();
    variable_slot = slots[--count];
    while (count > 0)
        threadTlsFree(slots[--count]);
}

void *__emutls_get_address(Variable *variable) {
    size_t index = __atomic_load_n(&variable->index, __ATOMIC_ACQUIRE);
    if (index == 0) {
        /* Another constructor can run before the one above. */
        take_last_slot();
        mutexLock(&variable_lock);
        index = variable->index;
        if (index == 0) {
            index = ++variable_count;
            __atomic_store_n(&variable->index, index, __ATOMIC_RELEASE);
        }
        mutexUnlock(&variable_lock);
    }

    Variables *all = threadTlsGet(variable_slot);
    if (all == NULL || all->count < index) {
        size_t old = all == NULL ? 0 : all->count;
        size_t count = index + 16;
        all = realloc(all, sizeof(Variables) + count * sizeof(void *));
        if (all == NULL)
            abort();
        memset(&all->values[old], 0, (count - old) * sizeof(void *));
        all->count = count;
        threadTlsSet(variable_slot, all);
    }

    void *value = all->values[index - 1];
    if (value == NULL) {
        size_t align = variable->align < 16 ? 16 : variable->align;
        value = memalign(align, variable->size);
        if (value == NULL)
            abort();
        if (variable->initial != NULL)
            memcpy(value, variable->initial, variable->size);
        else
            memset(value, 0, variable->size);
        all->values[index - 1] = value;
    }
    return value;
}
