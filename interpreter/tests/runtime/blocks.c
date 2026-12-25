/* The blocks of tasks that ended, which the threads of the pool keep for the next ones (choice 4142), on their own.
   `compiled_blocks_kept` puts this after the C of a small program with tasks, whose `main` it renames, and builds it with
   SG_BLOCKS_KEPT, as a release build is with its allocator. */
#undef main
enum { THREADS = 9, ROUNDS = 6000, ON_HAND = 300 };
static _Noreturn void hurt(const char* what) {
    fprintf(stderr, "%s\n", what);
    exit(1);
}
static sg_worker workers[THREADS + 2];
/* What a thread has been given by the one before it. */
static struct { sg_mtx lock; void* list[ON_HAND]; int n; } boxes[THREADS];
/* 230 and 256 are of one size for the blocks: one may get what the other gave back. */
static const size_t sizes[] = { sizeof(sg_task) + 8, 230, 256, 384, 385, 1024, 1025, 3000 };
/* The bytes of a block after what the runtime keeps in it say who made it and how large it is; a block that two were given at
   once says something else to one of them. */
static void marks(void* p, size_t size, unsigned char who) {
    memcpy((char*)p + sizeof(sg_task), &size, sizeof size > size - sizeof(sg_task) ? size - sizeof(sg_task) : sizeof size);
    if (size > sizeof(sg_task) + sizeof size) memset((char*)p + sizeof(sg_task) + sizeof size, who, size - sizeof(sg_task) - sizeof size);
}
static void ends(void* p) {
    size_t size;
    memcpy(&size, (char*)p + sizeof(sg_task), sizeof size);
    if (size < sizeof(sg_task) + 8 || size > 3000) hurt("a block was given to two at once (its size)");
    const unsigned char* bytes = (const unsigned char*)p + sizeof(sg_task) + sizeof size;
    for (size_t i = 1; i < size - sizeof(sg_task) - sizeof size; i++) {
        if (bytes[i] != bytes[0]) hurt("a block was given to two at once");
    }
    sg_task_free(p);
}
/* Starts tasks and hands them to the next thread, and ends those it was handed. The last thread is none of the pool's. */
static SG_THREAD_MAIN(starts_and_ends, arg) {
    int me = (int)(intptr_t)arg - 1;
    sg_worker_now = me == THREADS - 1 ? NULL : &workers[me];
    uint32_t dice = (uint32_t)me * 7919u + 1;
    for (int i = 0; i < ROUNDS; i++) {
        dice = dice * 1664525u + 1013904223u;
        int many = (int)(dice >> 16) % 40;
        int to = (me + 1 + (int)(dice >> 24) % (THREADS - 1)) % THREADS;
        for (int k = 0; k < many; k++) {
            size_t size = sizes[(dice >> 8) % (sizeof sizes / sizeof sizes[0])];
            void* p = sg_task_block(size, (dice & 64) && size == 384 ? 64 : 16);
            marks(p, size, (unsigned char)(me + 1));
            sg_mtx_lock(&boxes[to].lock);
            bool room = boxes[to].n < ON_HAND;
            if (room) boxes[to].list[boxes[to].n++] = p;
            sg_mtx_unlock(&boxes[to].lock);
            if (!room) ends(p);
        }
        void* mine[ON_HAND];
        sg_mtx_lock(&boxes[me].lock);
        int n = boxes[me].n;
        memcpy(mine, boxes[me].list, (size_t)n * sizeof mine[0]);
        boxes[me].n = 0;
        sg_mtx_unlock(&boxes[me].lock);
        for (int k = 0; k < n; k++) ends(mine[k]);
    }
    return SG_THREAD_END;
}
/* The counts say what is there: of each thread, and of what is on its way, which is never more than it may be. */
static void counts_hold(void) {
    size_t bytes = 0;
    for (int u = 1; u <= SG_BLOCK_SIZES; u++) {
        for (sg_kept_block* run = sg_blocks_on_way.runs[u]; run; run = run->run) {
            int n = 0;
            for (sg_kept_block* b = run; b; b = b->next) n++;
            if (n != SG_BLOCK_RUN) hurt("a run on its way has another number of blocks");
            bytes += (size_t)n * (size_t)u * SG_BLOCK_UNIT;
        }
        for (size_t w = 0; w < sizeof workers / sizeof workers[0]; w++) {
            int n = 0;
            for (sg_kept_block* b = workers[w].blocks[u]; b; b = b->next) n++;
            if (n != workers[w].kept[u] || n >= 2 * SG_BLOCK_RUN) hurt("a thread keeps another number of blocks than it says, or too many");
        }
    }
    if (bytes != sg_blocks_on_way.bytes || bytes > SG_BLOCKS_MOST) hurt("another number of bytes is on its way than is said, or too many");
}
int main(void) {
    /* How a block came, by its size and alignment. */
    void* of_1024 = sg_task_block(1024, 16);
    void* of_1025 = sg_task_block(1025, 16);
    void* aligned = sg_task_block(384, 64);
    if (((sg_task*)of_1024)->block != 32 || ((sg_task*)of_1025)->block != 0 || ((sg_task*)aligned)->block != SG_BLOCK_ALIGNED) hurt("a block came in another way");
    if ((uintptr_t)aligned % 64) hurt("a block is not aligned");
    sg_task_free(of_1024);
    sg_task_free(of_1025);
    sg_task_free(aligned);
    counts_hold();
    /* One thread ends what another starts: the blocks come back to the one that starts, and no new one is taken. */
    enum { ONCE = 1000 };
    static void* first[ONCE];
    static void* again[ONCE];
    sg_worker_now = &workers[THREADS];
    for (int i = 0; i < ONCE; i++) first[i] = sg_task_block(384, 16);
    sg_worker_now = &workers[THREADS + 1];
    for (int i = 0; i < ONCE; i++) sg_task_free(first[i]);
    counts_hold();
    sg_worker_now = &workers[THREADS];
    int back = 0;
    for (int i = 0; i < ONCE; i++) again[i] = sg_task_block(384, 16);
    for (int i = 0; i < ONCE; i++) {
        for (int k = 0; k < ONCE && first[k]; k++) {
            if (again[i] == first[k]) {
                back++;
                break;
            }
        }
    }
    if (back < ONCE - 2 * SG_BLOCK_RUN) hurt("the blocks of ended tasks did not come back");
    for (int i = 0; i < ONCE; i++) sg_task_free(again[i]);
    /* More than may be on its way goes back to the allocator. */
    enum { MANY = 4000 };
    static void* many[MANY];
    for (int i = 0; i < MANY; i++) many[i] = sg_task_block(640, 16);
    for (int i = 0; i < MANY; i++) sg_task_free(many[i]);
    counts_hold();
    sg_worker_now = NULL;
    for (int i = 0; i < THREADS; i++) sg_mtx_init(&boxes[i].lock);
    sg_thread threads[THREADS];
    for (int i = 0; i < THREADS; i++) {
        if (sg_thread_start(&threads[i], starts_and_ends, (void*)(intptr_t)(i + 1), false) != 0) hurt("no thread");
    }
    for (int i = 0; i < THREADS; i++) sg_thread_join(threads[i]);
    for (int i = 0; i < THREADS; i++) {
        for (int k = 0; k < boxes[i].n; k++) ends(boxes[i].list[k]);
    }
    counts_hold();
    puts("ok");
    return 0;
}
