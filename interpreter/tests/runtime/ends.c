/* The thread of `main` stays until the process is gone (choice 4119). `compiled_main_stays_to_the_end` puts this after the C of a
   small program with tasks. As the process ends, after `main`, it looks at the lists that thread is in, as
   the thread of the clock and those of tasks may at that moment. */
static void ends_looked(void) {
    /* The look at who computes goes through its list only where there is something to look for. */
    sg_core_mtx_lock(&sg_spares_lock);
    sg_tasks_beside = 1;
    sg_core_mtx_unlock(&sg_spares_lock);
    (void)sg_tasks_look();
    int mains = 0;
    sg_core_mtx_lock(&sg_mes_lock);
    for (sg_me_t* m = sg_mes.next; m != &sg_mes; m = m->next) mains += m->order == -1;
    sg_core_mtx_unlock(&sg_mes_lock);
    fputs(mains == 1 ? "looked\n" : "the thread of `main` is not in the list\n", stderr);
}
__attribute__((constructor)) static void ends_begins(void) { atexit(ends_looked); }
