/* Runs one program and tells what the system says of it (choice 4124):

       once FD PROGRAM [ARGUMENT...]

   writes "status seconds user system peak" to the descriptor FD: the word of `wait4`, the seconds on the clock from before
   the program was started until it had ended, those of the processor in the program and in the system for it, on every core
   together, and its largest resident set in KB. `measure.py` starts every program through it on Linux. There the largest
   resident set of a process counts what the process that started it held, until `exec` gave it a memory of its own: started
   by Python, a program of 2 MB seems to hold 20. This one holds less than any program that is measured. */
#define _GNU_SOURCE
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static double of(struct timeval t) { return (double)t.tv_sec + (double)t.tv_usec / 1e6; }

int main(int argc, char **argv) {
    if (argc < 3) return 2;
    int told = atoi(argv[1]), status;
    fcntl(told, F_SETFD, FD_CLOEXEC);
    struct timespec from, to;
    struct rusage used;
    clock_gettime(CLOCK_MONOTONIC, &from);
    pid_t starter = getpid(), program = fork();
    if (program < 0) return 2;
    if (program == 0) {
        /* The one that watches for a program that hangs kills this one, and the program goes with it. */
        prctl(PR_SET_PDEATHSIG, SIGKILL);
        if (getppid() != starter) _exit(127);
        execv(argv[2], argv + 2);
        perror(argv[2]);
        _exit(127);
    }
    if (wait4(program, &status, 0, &used) != program) return 2;
    clock_gettime(CLOCK_MONOTONIC, &to);
    double seconds = (double)(to.tv_sec - from.tv_sec) + (double)(to.tv_nsec - from.tv_nsec) / 1e9;
    dprintf(told, "%d %.9f %.6f %.6f %ld\n", status, seconds, of(used.ru_utime), of(used.ru_stime), used.ru_maxrss);
    return 0;
}
