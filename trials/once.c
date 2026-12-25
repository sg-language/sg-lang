/* Runs a program, once or many times one after another, and tells what the system says of it (choices 4124, 4322):

       once FD TIMES PROGRAM [ARGUMENT...]

   writes "status seconds user system peak" to the descriptor FD: the word of `wait4`, the seconds on the clock from before
   the program was started until it had ended, those of the processor in the program and in the system for it, on every core
   together, and its largest resident set in KB. Of a program run TIMES times the seconds are those of all its runs together
   and the resident set is the mean of theirs; every run must end as the first did. `measure.py` starts every program through it on
   Linux. There the largest resident set of a process counts what the process that started it held, until `exec` gave it a
   memory of its own: started by Python, a program of 2 MB seems to hold 20. This one holds less than any program that is
   measured. On macOS `measure.py` takes it for the programs that are run many times, which Python would start more slowly than
   some of them run. */
#define _GNU_SOURCE
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#ifdef __linux__
#include <sys/prctl.h>
#endif
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static double of(struct timeval t) { return (double)t.tv_sec + (double)t.tv_usec / 1e6; }

int main(int argc, char **argv) {
    if (argc < 4) return 2;
    int told = atoi(argv[1]), first = 0;
    long times = atol(argv[2]);
    if (times < 1) return 2;
    fcntl(told, F_SETFD, FD_CLOEXEC);
    struct timespec from, to;
    double user = 0, in_system = 0, peak = 0;
    pid_t starter = getpid();
    clock_gettime(CLOCK_MONOTONIC, &from);
    for (long i = 0; i < times; i++) {
        struct rusage used;
        int status;
        pid_t program = fork();
        if (program < 0) return 2;
        if (program == 0) {
#ifdef __linux__
            /* The one that watches for a program that hangs kills this one, and the program goes with it. */
            prctl(PR_SET_PDEATHSIG, SIGKILL);
#endif
            if (getppid() != starter) _exit(127);
            execv(argv[3], argv + 3);
            perror(argv[3]);
            _exit(127);
        }
        if (wait4(program, &status, 0, &used) != program) return 2;
        if (i == 0) first = status;
        if (status != first) {
            fprintf(stderr, "run %ld of %s ended with the status %d, the first with %d\n", i + 1, argv[3], status, first);
            return 3;
        }
        user += of(used.ru_utime);
        in_system += of(used.ru_stime);
        peak += (double)used.ru_maxrss;
    }
    clock_gettime(CLOCK_MONOTONIC, &to);
    double seconds = (double)(to.tv_sec - from.tv_sec) + (double)(to.tv_nsec - from.tv_nsec) / 1e9;
#ifdef __APPLE__
    peak /= 1024; /* told in bytes here, in KB on Linux */
#endif
    dprintf(told, "%d %.9f %.6f %.6f %.0f\n", first, seconds, user, in_system, peak / (double)times);
    return 0;
}
