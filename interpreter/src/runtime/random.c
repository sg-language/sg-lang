#if defined(__linux__) && (defined(__x86_64__) || defined(__aarch64__)) && !SG_FREESTANDING \
    && (defined(SG_OWN_RANDOM) || !(defined(__GLIBC__) && (__GLIBC__ > 2 || (__GLIBC__ == 2 && __GLIBC_MINOR__ >= 41))))
#include <elf.h>
#include <sys/auxv.h>
typedef ssize_t (*sg_vgetrandom)(void*, size_t, unsigned int, void*, size_t);
/* What the kernel says of the memory it keeps the state of a thread in: `struct vgetrandom_opaque_params`. */
typedef struct { uint32_t size, prot, flags, reserved[13]; } sg_vgetrandom_needs;
/* A place for the state of one thread. The kernel may empty that memory when it is short of it, so the list of the
   places no thread has is kept beside them. None goes back to the system: there are as many as threads asked at once. */
typedef struct sg_random_place { void* state; struct sg_random_place* next; } sg_random_place;
static sg_vgetrandom sg_random_call;
static sg_vgetrandom_needs sg_random_needs;
static sg_random_place* sg_random_free;
static pthread_mutex_t sg_random_lock = PTHREAD_MUTEX_INITIALIZER;
static pthread_once_t sg_random_once = PTHREAD_ONCE_INIT;
/* Holds the place of each thread too, so that one that ends gives it back, a thread that C started among them. */
static pthread_key_t sg_random_key;
static _Thread_local sg_random_place* sg_random_mine;
/* How often this thread has asked without a place, or -1 when it is not to have one. */
static _Thread_local int sg_random_asked;

/* The function `name` of the vDSO, whose ELF file the kernel has put at `base`, or NULL. */
static void* sg_vdso_function(uintptr_t base, const char* name) {
    if (!base) return NULL;
    const Elf64_Ehdr* file = (const Elf64_Ehdr*)base;
    const Elf64_Phdr* part = (const Elf64_Phdr*)(base + file->e_phoff);
    const Elf64_Dyn* dynamic = NULL;
    uintptr_t moved = 0;
    bool loaded = false;
    for (int i = 0; i < file->e_phnum; i++) {
        if (part[i].p_type == PT_LOAD && !loaded) {
            moved = base + part[i].p_offset - part[i].p_vaddr;
            loaded = true;
        } else if (part[i].p_type == PT_DYNAMIC) {
            dynamic = (const Elf64_Dyn*)(base + part[i].p_offset);
        }
    }
    if (!loaded || !dynamic) return NULL;
    const char* texts = NULL;
    const Elf64_Sym* symbols = NULL;
    const uint32_t* hash = NULL;
    const uint32_t* gnu = NULL;
    for (; dynamic->d_tag != DT_NULL; dynamic++) {
        const void* at = (const void*)(moved + dynamic->d_un.d_ptr);
        if (dynamic->d_tag == DT_STRTAB) texts = at;
        else if (dynamic->d_tag == DT_SYMTAB) symbols = at;
        else if (dynamic->d_tag == DT_HASH) hash = at;
        else if (dynamic->d_tag == DT_GNU_HASH) gnu = at;
    }
    if (!texts || !symbols || (!hash && !gnu)) return NULL;
    /* How many symbols there are only the tables of hashes say: one in a word, the other by the end of its last chain. */
    uint32_t count = 0;
    if (hash) {
        count = hash[1];
    } else {
        const uint32_t* buckets = gnu + 4 + gnu[2] * 2;
        const uint32_t* chains = buckets + gnu[0];
        for (uint32_t i = 0; i < gnu[0]; i++) if (buckets[i] > count) count = buckets[i];
        if (count) {
            while (!(chains[count - gnu[1]] & 1)) count++;
            count++;
        }
    }
    for (uint32_t i = 0; i < count; i++)
        if (ELF64_ST_TYPE(symbols[i].st_info) == STT_FUNC && symbols[i].st_shndx != SHN_UNDEF && strcmp(texts + symbols[i].st_name, name) == 0)
            return (void*)(moved + symbols[i].st_value);
    return NULL;
}
static void sg_random_give_back(void* given) {
    sg_random_place* place = given;
    /* What still runs in this thread, the end of another library's part of it, asks the kernel: the place may have a
       new owner by then. */
    sg_random_mine = NULL;
    sg_random_asked = -1;
    pthread_mutex_lock(&sg_random_lock);
    place->next = sg_random_free;
    sg_random_free = place;
    pthread_mutex_unlock(&sg_random_lock);
}
static void sg_random_begin(void) {
#if defined(__x86_64__)
    const char* name = "__vdso_getrandom";
#else
    const char* name = "__kernel_getrandom";
#endif
    sg_vgetrandom call = (sg_vgetrandom)(uintptr_t)sg_vdso_function(getauxval(AT_SYSINFO_EHDR), name);
    /* Asked with no place and a size of all ones, it says what a place needs. */
    if (call && call(NULL, 0, 0, &sg_random_needs, ~(size_t)0) == 0 && sg_random_needs.size > 0 && sg_random_needs.size <= 4096
        && pthread_key_create(&sg_random_key, sg_random_give_back) == 0) sg_random_call = call;
}
/* A place no thread has, from the list or from a new page; NULL when there is no memory. None lies across two pages,
   as the kernel asks, and no two share a line of the cache. */
static sg_random_place* sg_random_take(void) {
    pthread_mutex_lock(&sg_random_lock);
    if (!sg_random_free) {
        size_t page = (size_t)sysconf(_SC_PAGESIZE), size = ((size_t)sg_random_needs.size + 63) & ~(size_t)63, count = page / size;
        uint8_t* states = mmap(NULL, page, (int)sg_random_needs.prot, (int)sg_random_needs.flags, -1, 0);
        sg_random_place* places = states == MAP_FAILED ? NULL : malloc(count * sizeof *places);
        if (places) {
            SG_KEPT(1);
            for (size_t i = 0; i < count; i++) places[i] = (sg_random_place){ states + i * size, i + 1 < count ? &places[i + 1] : NULL };
            sg_random_free = places;
        } else if (states != MAP_FAILED) {
            munmap(states, page);
        }
    }
    sg_random_place* taken = sg_random_free;
    if (taken) sg_random_free = taken->next;
    pthread_mutex_unlock(&sg_random_lock);
    return taken;
}
static void sg_random_fill(uint8_t* p, int64_t n, const char* loc) {
    /* A thread takes a place when it asks for the fourth time: what needs a seed or a key alone pays for nothing. */
    if (!sg_random_mine && sg_random_asked >= 0 && ++sg_random_asked > 3) {
        pthread_once(&sg_random_once, sg_random_begin);
        if (sg_random_call) sg_random_mine = sg_random_take();
        if (sg_random_mine && pthread_setspecific(sg_random_key, sg_random_mine) != 0) sg_random_give_back(sg_random_mine);
        /* This kernel has none, or there is no memory: this thread does not try again. */
        if (!sg_random_mine) sg_random_asked = -1;
    }
    while (sg_random_mine && n > 0) {
        ssize_t got = sg_random_call(p, (size_t)n, 0, sg_random_mine->state, sg_random_needs.size);
        if (got <= 0) break;
        p += got;
        n -= got;
    }
    if (n > 0) sg_entropy(p, n, loc);
}
#else
#define sg_random_fill sg_entropy
#endif
