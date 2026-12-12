/* Whether the bit was set already, after setting it where the processor has it; and the bit put
   back as it was, given that answer. Not `static`: the test of time calls them. */
int sg_dit_begin(void);
void sg_dit_end(int was);

#if !SG_FREESTANDING && !defined(SG_NO_DIT) && (defined(__aarch64__) || defined(_M_ARM64))
#if defined(__APPLE__)
#include <sys/sysctl.h>
#elif defined(__linux__)
#include <sys/auxv.h>
#endif

/* 1 asked, 2 the bit, 4 on Apple the instruction `sb`. */
static int sg_dit_features = 0;

#if defined(_WIN32)
/* 1 while this thread reads the bit to learn whether there is one, 2 once the processor refused
   the instruction. */
static _Thread_local volatile int sg_dit_probing = 0;

static LONG CALLBACK sg_dit_refused(EXCEPTION_POINTERS* e) {
    if (sg_dit_probing != 1 || e->ExceptionRecord->ExceptionCode != EXCEPTION_ILLEGAL_INSTRUCTION)
        return EXCEPTION_CONTINUE_SEARCH;
    sg_dit_probing = 2;
    e->ContextRecord->Pc += 4;
    return EXCEPTION_CONTINUE_EXECUTION;
}
#endif

static int sg_dit_ask(void) {
    int found = 1;
#if defined(__APPLE__)
    int has = 0;
    size_t size = sizeof has;
    if (sysctlbyname("hw.optional.arm.FEAT_DIT", &has, &size, NULL, 0) == 0 && has) found |= 2;
    has = 0;
    size = sizeof has;
    if (sysctlbyname("hw.optional.arm.FEAT_SB", &has, &size, NULL, 0) == 0 && has) found |= 4;
#elif defined(__linux__)
    if (getauxval(AT_HWCAP) & (1UL << 24)) found |= 2; /* HWCAP_DIT */
#elif defined(_WIN32)
    /* Windows has no call for it, and the copy of ID_AA64PFR0_EL1 it keeps can say no where the
       processor has it (a machine of Azure under Hyper-V): the bit is read, and a processor
       without it refuses the instruction, which the handler passes over on this thread alone. */
    PVOID handler = AddVectoredExceptionHandler(1, sg_dit_refused);
    if (handler) {
        unsigned long long bits = 0;
        sg_dit_probing = 1;
        __asm__ __volatile__("mrs %0, s3_3_c4_c2_5" : "+r"(bits) :: "memory");
        if (sg_dit_probing == 1) found |= 2;
        sg_dit_probing = 0;
        RemoveVectoredExceptionHandler(handler);
    }
#endif
    __atomic_store_n(&sg_dit_features, found, __ATOMIC_RELAXED);
    return found;
}

int sg_dit_begin(void) {
    int found = __atomic_load_n(&sg_dit_features, __ATOMIC_RELAXED);
    if (!found) found = sg_dit_ask();
    if (!(found & 2)) return 0;
    unsigned long long bits;
    /* DIT read and written by the numbers of the instructions: an assembler that does not know
       ARMv8.4 takes them. */
    __asm__ __volatile__("mrs %0, s3_3_c4_c2_5" : "=r"(bits));
    if (bits & (1ULL << 24)) return 1;
    __asm__ __volatile__(".inst 0xd503415f" ::: "memory"); /* msr dit, #1 */
#if defined(__APPLE__)
    /* Apple asks for a barrier to speculation after the bit is set. */
    if (found & 4) __asm__ __volatile__(".inst 0xd50330ff" ::: "memory"); /* sb */
    else __asm__ __volatile__("dsb nsh\n\tisb" ::: "memory");
#endif
    return 0;
}

void sg_dit_end(int was) {
    if (was || !(__atomic_load_n(&sg_dit_features, __ATOMIC_RELAXED) & 2)) return;
    __asm__ __volatile__(".inst 0xd503405f" ::: "memory"); /* msr dit, #0 */
}
#else
int sg_dit_begin(void) { return 0; }
void sg_dit_end(int was) { (void)was; }
#endif
