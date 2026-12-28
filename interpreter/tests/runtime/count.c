/* The count of blocks at the end of a program, `sg_blocks_left`, on its own. `the_count_of_blocks_looks_again` puts this
   after the C of a small program with tasks, whose `main` it renames. A thread of the runtime may hold a block a moment
   longer than the program does, or say a moment later that the runtime keeps one fewer: the count then finds one too many,
   or one too few, at its first look, and none once it has looked again (choice 4524). Built with `-DSG_COUNT_AGAIN_NS=0`
   it looks once, as it did before, and has to tell of both: a count that could not see them would prove nothing here. A
   block that nobody gives back is told either way. */
#undef main
static _Noreturn void hurt(const char* what) {
    fprintf(stderr, "%s\n", what);
    exit(1);
}
static void rest(int64_t ns) {
#if defined(_WIN32)
    Sleep((DWORD)((ns + 999999) / 1000000));
#else
    struct timespec t = { (time_t)(ns / 1000000000), (long)(ns % 1000000000) };
    nanosleep(&t, NULL);
#endif
}
/* Set as the count begins, and once it has said what it found. */
static int begun, said;
/* Until the moment the other thread is done with what the count is to find: 5 ms after the count began where it looks
   again, which is long after its first look and long before its last; after it has spoken where it looks once. */
static void waits(void) {
#if SG_COUNT_AGAIN_NS == 0
    while (!__atomic_load_n(&said, __ATOMIC_ACQUIRE)) rest(100000);
#else
    while (!__atomic_load_n(&begun, __ATOMIC_ACQUIRE)) rest(100000);
    rest(5000000);
#endif
}
/* A block of the program that a thread of the runtime still holds as the program ends. */
static SG_THREAD_MAIN(gives_back, block) {
    waits();
    free(block);
    return SG_THREAD_END;
}
/* A block the runtime kept and has given back, which it says only now. */
static SG_THREAD_MAIN(keeps_fewer, unused) {
    (void)unused;
    waits();
    SG_KEPT(-1);
    return SG_THREAD_END;
}
/* What the count says while `other` is at work on `block`. */
static bool counted(sg_thread_body other, void* block) {
    sg_thread thread;
    __atomic_store_n(&begun, 0, __ATOMIC_RELEASE);
    __atomic_store_n(&said, 0, __ATOMIC_RELEASE);
    if (sg_thread_start(&thread, other, block, false) != 0) hurt("no thread");
    __atomic_store_n(&begun, 1, __ATOMIC_RELEASE);
    bool told = sg_blocks_left("the program", 0);
    __atomic_store_n(&said, 1, __ATOMIC_RELEASE);
    sg_thread_join(thread);
    return told;
}
int main(void) {
    bool once = SG_COUNT_AGAIN_NS == 0;
    if (sg_blocks_left("the program", 0)) hurt("blocks before any was taken");

    if (counted(gives_back, malloc(24)) != once) hurt(once ? "one look did not see the block a thread still held" : "a block given back a moment later was told as a leak");
    if (sg_blocks_left("the program", 0)) hurt("the block a thread gave back is still counted");

    void* kept = malloc(24);
    SG_KEPT(1);
    free(kept);
    if (counted(keeps_fewer, NULL) != once) hurt(once ? "one look did not see the block the runtime no longer keeps" : "a block said a moment later to be kept no more was told as a leak");
    if (sg_blocks_left("the program", 0)) hurt("the block the runtime kept is still counted");

    void* lost = malloc(24);
    if (!sg_blocks_left("the program", 0)) hurt("a block that nobody gives back was not told");
    free(lost);
    puts("ok");
    return 0;
}
