// `runner` in Go, on `os/exec` (choice 4325). See ../sg/runner.sg for what it does and what it prints. Go has one kind of
// function, which may always wait, so each job has a goroutine.
package main

import (
	"bufio"
	"bytes"
	"cmp"
	"context"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"syscall"
	"time"
	"unicode/utf8"

	"github.com/spf13/pflag"
)

// How much of the end of a log is looked at for its last lines.
const tailBytes = 8192

type job struct {
	name  string
	needs []string
	words []string
}

type options struct {
	logs    string
	jobs    int
	seconds int
	tail    int
}

type done struct {
	place int
	// What became of it, as it is printed; empty when it passed.
	failed string
	bytes  int64
	err    error
}

func jobsAt(path string) ([]job, error) {
	file, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	var jobs []job
	lines := bufio.NewScanner(file)
	lines.Buffer(make([]byte, 65536), 1<<30)
	number := 0
	for lines.Scan() {
		number++
		line := lines.Text()
		if strings.TrimSpace(line) == "" || strings.HasPrefix(line, "#") {
			continue
		}
		name, rest, _ := strings.Cut(line, ":")
		needs, words, _ := strings.Cut(rest, ";")
		one := job{name: strings.TrimSpace(name), needs: strings.Fields(needs), words: strings.Fields(words)}
		// The name is that of a file too.
		if one.name == "" || strings.Contains(one.name, "/") || len(one.words) == 0 {
			return nil, fmt.Errorf("%s, line %d: not `NAME: NEEDS ; COMMAND`", path, number)
		}
		jobs = append(jobs, one)
	}
	return jobs, lines.Err()
}

// Whose turn it is: the jobs that come after each one, how many each still waits for, and those that wait for none, in the
// order they came to.
type order struct {
	after [][]int
	waits []int
	ready []int
}

func (order *order) passed(place int) {
	for _, after := range order.after[place] {
		order.waits[after]--
		if order.waits[after] == 0 {
			order.ready = append(order.ready, after)
		}
	}
}

func orderOf(jobs []job) (*order, error) {
	places := make(map[string]int, len(jobs))
	for place, job := range jobs {
		if _, there := places[job.name]; there {
			return nil, fmt.Errorf("two jobs named %s", job.name)
		}
		places[job.name] = place
	}
	turns := &order{after: make([][]int, len(jobs)), waits: make([]int, len(jobs))}
	for place, job := range jobs {
		turns.waits[place] = len(job.needs)
		if len(job.needs) == 0 {
			turns.ready = append(turns.ready, place)
		}
		for _, need := range job.needs {
			before, there := places[need]
			if !there {
				return nil, fmt.Errorf("%s needs %s, which is no job", job.name, need)
			}
			turns.after[before] = append(turns.after[before], place)
		}
	}
	// Every job comes to its turn, unless some wait for each other.
	ahead := order{after: turns.after, waits: slices.Clone(turns.waits), ready: slices.Clone(turns.ready)}
	for next := 0; next < len(ahead.ready); next++ {
		ahead.passed(ahead.ready[next])
	}
	if len(ahead.ready) < len(jobs) {
		stuck := slices.IndexFunc(ahead.waits, func(left int) bool { return left > 0 })
		return nil, fmt.Errorf("%s waits for itself, or for jobs that do", jobs[stuck].name)
	}
	return turns, nil
}

func logOf(logs, name string) string {
	return filepath.Join(logs, name+".log")
}

func run(place int, job *job, options *options) done {
	ended := done{place: place}
	log, err := os.Create(logOf(options.logs, job.name))
	if err != nil {
		return done{err: err}
	}
	defer log.Close()
	ctx, cancel := context.WithTimeout(context.Background(), time.Duration(options.seconds)*time.Second)
	defer cancel()
	command := exec.CommandContext(ctx, job.words[0], job.words[1:]...)
	command.Dir = options.logs
	command.Env = append(command.Environ(), "RUNNER_JOB="+job.name)
	command.Stdout, command.Stderr = log, log
	err = command.Run()
	var status *exec.ExitError
	switch {
	case err == nil:
	case ctx.Err() != nil:
		ended.failed = fmt.Sprintf("was stopped after %d s", options.seconds)
	case errors.As(err, &status):
		ended.failed = fmt.Sprintf("exited with code %d", status.ExitCode())
		if how, ok := status.Sys().(syscall.WaitStatus); ok && how.Signaled() {
			ended.failed = fmt.Sprintf("was stopped by signal %d", how.Signal())
		}
	default:
		ended.failed = "was not started"
		if _, err := fmt.Fprintf(log, "%s cannot be started\n", job.words[0]); err != nil {
			return done{err: err}
		}
	}
	info, err := log.Stat()
	if err != nil {
		return done{err: err}
	}
	ended.bytes = info.Size()
	return ended
}

// Runs them all, and gives which passed, why the others that ran did not, and the bytes of their logs.
func runAll(jobs []job, turns *order, options *options) (ran []bool, failed []string, bytes int64, err error) {
	ran, failed = make([]bool, len(jobs)), make([]string, len(jobs))
	ended := make(chan done, options.jobs)
	next, running := 0, 0
	for next < len(turns.ready) || running > 0 {
		for ; next < len(turns.ready) && running < options.jobs; next++ {
			place := turns.ready[next]
			go func() { ended <- run(place, &jobs[place], options) }()
			running++
		}
		one := <-ended
		running--
		if one.err != nil {
			return nil, nil, 0, one.err
		}
		ran[one.place], failed[one.place] = true, one.failed
		bytes += one.bytes
		if one.failed == "" {
			turns.passed(one.place)
		}
	}
	return ran, failed, bytes, nil
}

// The last lines of a log, no more than `most`, each behind a `| `.
func lastLines(path string, most int) (string, error) {
	file, err := os.Open(path)
	if err != nil {
		return "", err
	}
	defer file.Close()
	info, err := file.Stat()
	if err != nil {
		return "", err
	}
	start := max(info.Size()-tailBytes, 0)
	held := make([]byte, tailBytes)
	got, err := file.ReadAt(held, start)
	if err != nil && err != io.EOF {
		return "", err
	}
	held = held[:got]
	// The first line is cut where the look at it does not begin with the file.
	if start > 0 {
		if end := bytes.IndexByte(held, '\n'); end >= 0 {
			held = held[end+1:]
		} else {
			held = nil
		}
	}
	if !utf8.Valid(held) {
		return "  | not a text\n", nil
	}
	lines := slices.Collect(strings.Lines(string(held)))
	var out strings.Builder
	for _, line := range lines[max(len(lines)-most, 0):] {
		fmt.Fprintf(&out, "  | %s\n", strings.TrimSuffix(strings.TrimSuffix(line, "\n"), "\r"))
	}
	return out.String(), nil
}

func runner(path string, options *options) (bool, error) {
	jobs, err := jobsAt(path)
	if err != nil {
		return false, err
	}
	turns, err := orderOf(jobs)
	if err != nil {
		return false, err
	}
	if err := os.MkdirAll(options.logs, 0o777); err != nil {
		return false, err
	}
	ran, failed, bytes, err := runAll(jobs, turns, options)
	if err != nil {
		return false, err
	}
	passed, lost := 0, 0
	out := bufio.NewWriterSize(os.Stdout, 65536)
	defer out.Flush()
	for place := range jobs {
		if !ran[place] {
			continue
		}
		if failed[place] == "" {
			passed++
			continue
		}
		lost++
		last, err := lastLines(logOf(options.logs, jobs[place].name), options.tail)
		if err != nil {
			return false, err
		}
		fmt.Fprintf(out, "%s %s\n%s", jobs[place].name, failed[place], last)
	}
	fmt.Fprintf(out, "jobs %d, %d at once\npassed %d\nfailed %d\nskipped %d\nbytes %d\n", len(jobs), options.jobs, passed, lost, len(jobs)-passed-lost, bytes)
	return lost == 0, nil
}

func wrongUse(why string) {
	fmt.Fprintln(os.Stderr, "runner:", why)
	os.Exit(2)
}

func main() {
	usual, err := strconv.Atoi(cmp.Or(os.Getenv("RUNNER_JOBS"), strconv.Itoa(runtime.GOMAXPROCS(0))))
	if err != nil {
		wrongUse("RUNNER_JOBS is no number")
	}
	jobs := pflag.IntP("jobs", "j", usual, "Run no more than `N` at once")
	seconds := pflag.IntP("timeout", "t", 600, "Stop a job that is not done after `SECONDS`")
	tail := pflag.IntP("tail", "l", 3, "Show the last `LINES` of the log of a job that failed")
	pflag.Usage = func() {
		fmt.Fprint(os.Stderr, "Runs jobs that wait for one another, several at once.\n\nUsage: runner [OPTIONS] JOBS LOGS\n\nOptions:\n")
		pflag.PrintDefaults()
	}
	pflag.Parse()
	words := pflag.Args()
	if len(words) != 2 {
		wrongUse("give JOBS and LOGS")
	}
	if *jobs < 1 || *jobs > 1000 || *seconds < 1 || *seconds > 86400 || *tail < 0 || *tail > 100 {
		wrongUse("an option is out of its range")
	}
	passed, err := runner(words[0], &options{logs: words[1], jobs: *jobs, seconds: *seconds, tail: *tail})
	if err != nil {
		fmt.Fprintln(os.Stderr, "runner:", err)
		os.Exit(1)
	}
	if !passed {
		os.Exit(1)
	}
}
