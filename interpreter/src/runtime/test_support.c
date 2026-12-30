/* What the program of tests asks of the system (`test_runner.c`): it stands here, since no header may stand among what is made
   for the program (`units.rs`). */
#if !defined(_WIN32)
#include <fcntl.h>
#include <spawn.h>
#include <sys/wait.h>
#include <unistd.h>
#ifdef __APPLE__
#include <mach-o/dyld.h>
#endif
extern char** environ;
#endif

static int sg_test_error = 0;
/* A `try` in a test met an error: it is written, and the test has failed. */
static void sg_test_failed(sg_str text) {
    sg_out_flush();
    sg_etold("error: %.*s\n", text.len, (const char*)text.ptr);
    sg_test_error = 1;
}
