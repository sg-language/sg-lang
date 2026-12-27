// `http_client` in Go, on `net/http` (choice 4402). See ../sg/http_client.sg for what each command does and prints. One
// `http.Client` for the whole run, as its documentation asks for.
package main

import (
	"bytes"
	"context"
	"crypto/tls"
	"crypto/x509"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"mime/multipart"
	"net/http"
	"net/textproto"
	"net/url"
	"os"
	"path/filepath"
	"strconv"
	"sync"
	"time"
)

const usage = "usage: http_client calls URL COUNT | many URL TASKS CALLS MOST | h2 URL TASKS CALLS | json FROM TO TASKS ROUNDS | download URL [OUT] | " +
	"upload URL FILE | parts URL FOLDER TIMES | limit QUICK SLOW TASKS CALLS | rate URL A_SECOND SECONDS TASKS OUT [CA]"

const (
	limitOf      = 30 * time.Second
	shortLimitOf = 100 * time.Millisecond
)

// A status that was not looked for.
type status int

func (s status) Error() string { return fmt.Sprintf("the server answered %d", int(s)) }

// The transport of a program that asks one server much: as `http.DefaultTransport`, but that it keeps as many connections as
// are in use, where that one keeps two for a server and closes the others after each answer. `most` is the most there may be, 0 for
// no limit, and `kept` how many are kept for each server.
func transportOf(most, kept int) *http.Transport {
	transport := http.DefaultTransport.(*http.Transport).Clone()
	transport.MaxConnsPerHost = most
	transport.MaxIdleConns = 0
	transport.MaxIdleConnsPerHost = kept
	return transport
}

func clientOf(transport *http.Transport) *http.Client {
	return &http.Client{Transport: opening(transport)}
}

// Runs `one` in `tasks` goroutines and gives what each came to, or the first error, as `errgroup` does.
func each[T any](tasks int, one func(first int) (T, error)) ([]T, error) {
	var wait sync.WaitGroup
	found, wrong := make([]T, tasks), make([]error, tasks)
	for first := range tasks {
		wait.Go(func() { found[first], wrong[first] = one(first) })
	}
	wait.Wait()
	for _, err := range wrong {
		if err != nil {
			return nil, err
		}
	}
	return found, nil
}

// ---- calls, many and h2

type counted struct{ answers, bytes, sum, cut int64 }

// A body that came whole: its last byte says so.
func (c *counted) body(body []byte) {
	c.answers++
	c.bytes += int64(len(body))
	c.sum += int64(body[len(body)-1])
}

func total(all []counted) (sum counted) {
	for _, one := range all {
		sum.answers += one.answers
		sum.bytes += one.bytes
		sum.sum += one.sum
		sum.cut += one.cut
	}
	return sum
}

// The body of an answer whose status is 200.
func get(ctx context.Context, client *http.Client, address string) ([]byte, error) {
	request, err := http.NewRequestWithContext(ctx, http.MethodGet, address, nil)
	if err != nil {
		return nil, err
	}
	answer, err := client.Do(request)
	if err != nil {
		return nil, err
	}
	defer answer.Body.Close()
	if answer.StatusCode != http.StatusOK {
		return nil, status(answer.StatusCode)
	}
	return io.ReadAll(answer.Body)
}

func askAll(client *http.Client, address string, tasks, calls int) (counted, error) {
	all, err := each(tasks, func(int) (counted, error) {
		var all counted
		for range calls {
			body, err := get(context.Background(), client, address)
			if err != nil {
				return all, err
			}
			all.body(body)
		}
		return all, nil
	})
	return total(all), err
}

// ---- json

type line struct {
	SKU      string `json:"sku"`
	Name     string `json:"name"`
	Quantity int    `json:"quantity"`
	Cents    int64  `json:"cents"`
}

type order struct {
	ID       int64  `json:"id"`
	Customer string `json:"customer"`
	Email    string `json:"email"`
	Currency string `json:"currency"`
	Paid     bool   `json:"paid"`
	Lines    []line `json:"lines"`
}

type receipt struct {
	Bytes int64 `json:"bytes"`
	Check int64 `json:"check"`
	Parts int64 `json:"parts"`
}

type traded struct{ orders, lines, cents, missing, failed, bytes, check int64 }

// Reads the JSON of an answer whose status is 200. The body of another is read to its end, so that its connection is used again.
func readJSON(answer *http.Response, to any) error {
	defer answer.Body.Close()
	if answer.StatusCode != http.StatusOK {
		if _, err := io.Copy(io.Discard, answer.Body); err != nil {
			return err
		}
		return status(answer.StatusCode)
	}
	return json.UnmarshalRead(answer.Body, to)
}

func getJSON(client *http.Client, address string, to any) error {
	answer, err := client.Get(address)
	if err != nil {
		return err
	}
	return readJSON(answer, to)
}

func postJSON(client *http.Client, address string, value, to any) error {
	text, err := json.Marshal(value)
	if err != nil {
		return err
	}
	answer, err := client.Post(address, "application/json", bytes.NewReader(text))
	if err != nil {
		return err
	}
	return readJSON(answer, to)
}

func tradeAll(from, to string, tasks, rounds int) (traded, error) {
	client := clientOf(transportOf(0, tasks))
	found, err := each(tasks, func(first int) (all traded, err error) {
		for round := range rounds {
			var one order
			err := getJSON(client, fmt.Sprintf("%s/%d", from, (first+round*tasks)%100), &one)
			var refused status
			if errors.As(err, &refused) && refused == http.StatusNotFound {
				all.missing++
				continue
			}
			if errors.As(err, &refused) && refused == http.StatusInternalServerError {
				all.failed++
				continue
			}
			if err != nil {
				return all, err
			}
			all.orders++
			all.lines += int64(len(one.Lines))
			for _, line := range one.Lines {
				all.cents += line.Cents * int64(line.Quantity)
			}
			var receipt receipt
			if err := postJSON(client, to, &one, &receipt); err != nil {
				return all, err
			}
			all.bytes += receipt.Bytes
			all.check += receipt.Check
		}
		return all, nil
	})
	var all traded
	for _, one := range found {
		all.orders += one.orders
		all.lines += one.lines
		all.cents += one.cents
		all.missing += one.missing
		all.failed += one.failed
		all.bytes += one.bytes
		all.check += one.check
	}
	return all, err
}

// ---- download, upload and parts

func download(address, out string) (int64, error) {
	answer, err := clientOf(transportOf(0, 1)).Get(address)
	if err != nil {
		return 0, err
	}
	defer answer.Body.Close()
	if answer.StatusCode != http.StatusOK {
		return 0, status(answer.StatusCode)
	}
	var file *os.File
	if out != "" {
		if file, err = os.Create(out); err != nil {
			return 0, err
		}
		defer file.Close()
	}
	buffer := make([]byte, 65536)
	var all int64
	for {
		n, err := answer.Body.Read(buffer)
		all += int64(n)
		if file != nil {
			if _, err := file.Write(buffer[:n]); err != nil {
				return all, err
			}
		}
		if err == io.EOF {
			return all, nil
		}
		if err != nil {
			return all, err
		}
	}
}

func upload(address, path string) (receipt, error) {
	var found receipt
	file, err := os.Open(path)
	if err != nil {
		return found, err
	}
	info, err := file.Stat()
	if err != nil {
		return found, err
	}
	// The client closes the file.
	request, err := http.NewRequest(http.MethodPost, address, file)
	if err != nil {
		return found, err
	}
	request.ContentLength = info.Size()
	answer, err := clientOf(transportOf(0, 1)).Do(request)
	if err != nil {
		return found, err
	}
	return found, readJSON(answer, &found)
}

// The files of a folder written as the parts of a form into `to`, one after another.
func writeParts(to *multipart.Writer, folder string, names []string) error {
	for _, name := range names {
		head := textproto.MIMEHeader{}
		head.Set("Content-Disposition", multipart.FileContentDisposition("pictures", name))
		head.Set("Content-Type", "image/jpeg")
		part, err := to.CreatePart(head)
		if err != nil {
			return err
		}
		file, err := os.Open(filepath.Join(folder, name))
		if err != nil {
			return err
		}
		_, err = io.Copy(part, file)
		file.Close()
		if err != nil {
			return err
		}
	}
	return to.Close()
}

func uploadParts(address, folder string, times int) (receipt, error) {
	var all receipt
	client := clientOf(transportOf(0, 1))
	// In the order of their names.
	entries, err := os.ReadDir(folder)
	if err != nil {
		return all, err
	}
	names := make([]string, len(entries))
	for i, entry := range entries {
		names[i] = entry.Name()
	}
	for range times {
		body, to := io.Pipe()
		form := multipart.NewWriter(to)
		go func() { to.CloseWithError(writeParts(form, folder, names)) }()
		answer, err := client.Post(address, form.FormDataContentType(), body)
		if err != nil {
			return all, err
		}
		var one receipt
		if err := readJSON(answer, &one); err != nil {
			return all, err
		}
		all.Bytes += one.Bytes
		all.Check += one.Check
		all.Parts += one.Parts
	}
	return all, nil
}

// ---- limit

func limitAll(quick, slow string, tasks, calls int) (counted, error) {
	client := clientOf(transportOf(0, tasks))
	within := func(address string, limit time.Duration) ([]byte, error) {
		ctx, cancel := context.WithTimeout(context.Background(), limit)
		defer cancel()
		return get(ctx, client, address)
	}
	all, err := each(tasks, func(int) (counted, error) {
		var all counted
		for call := range calls {
			if slow != "-" && call%2 == 1 {
				if _, err := within(slow, shortLimitOf); !errors.Is(err, context.DeadlineExceeded) {
					return all, fmt.Errorf("an answer came before its time: %w", err)
				}
				all.cut++
				continue
			}
			body, err := within(quick, limitOf)
			if err != nil {
				return all, err
			}
			all.body(body)
		}
		return all, nil
	})
	return total(all), err
}

// ---- rate

func rate(transport *http.Transport, address string, aSecond, seconds, tasks int, out string) (int, error) {
	client := clientOf(transport)
	// The first call opens the connection, or the first of them, and is not counted.
	if _, err := get(context.Background(), client, address); err != nil {
		return 0, err
	}
	start := time.Now()
	found, err := each(tasks, func(first int) ([]time.Duration, error) {
		var took []time.Duration
		for call := first; call < aSecond*seconds; call += tasks {
			// A call that is due while the one before it is under way counts from when it was due; one the goroutine has slept
			// until counts from when it is awake.
			from := start.Add(time.Duration(call) * time.Second / time.Duration(aSecond))
			if early := time.Until(from); early > 0 {
				time.Sleep(early)
				from = time.Now()
			}
			if _, err := get(context.Background(), client, address); err != nil {
				return nil, err
			}
			took = append(took, time.Since(from))
		}
		return took, nil
	})
	if err != nil {
		return 0, err
	}
	text := make([]byte, 0, 1048576)
	calls := 0
	for _, one := range found {
		for _, took := range one {
			text = append(strconv.AppendInt(text, took.Nanoseconds(), 10), '\n')
			calls++
		}
	}
	return calls, os.WriteFile(out, text, 0o644)
}

// ---- the command line

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func number(text string, least, most int) int {
	n, err := strconv.Atoi(text)
	if err != nil || n < least || n > most {
		fail(2, usage)
	}
	return n
}

func done(err error) {
	if err != nil {
		fail(1, "http_client:", err)
	}
}

func main() {
	args := os.Args[1:]
	if len(args) < 2 {
		fail(2, usage)
	}
	address := args[1]
	if parsed, err := url.Parse(address); err != nil || !parsed.IsAbs() {
		fail(2, "http_client:", address, "is no address")
	}
	command, n := args[0], len(args)
	switch {
	case command == "calls" && n == 3:
		all, err := askAll(clientOf(transportOf(0, 1)), address, 1, number(args[2], 1, 1_000_000_000))
		done(err)
		fmt.Printf("answers %d\nbytes %d\nsum %d\n", all.answers, all.bytes, all.sum)
	case command == "many" && n == 5:
		tasks, most := number(args[2], 1, 100_000), number(args[4], 0, 100_000)
		kept := most
		if most == 0 {
			kept = tasks
		}
		all, err := askAll(clientOf(transportOf(most, kept)), address, tasks, number(args[3], 1, 1_000_000_000))
		done(err)
		fmt.Printf("answers %d\nbytes %d\nsum %d\n", all.answers, all.bytes, all.sum)
	case command == "h2" && n == 4:
		transport := transportOf(0, 1)
		transport.Protocols = new(http.Protocols)
		transport.Protocols.SetUnencryptedHTTP2(true)
		client := clientOf(transport)
		// The first call opens the connection, which the others find: Go begins one for each of those that find none.
		_, err := get(context.Background(), client, address)
		done(err)
		all, err := askAll(client, address, number(args[2], 1, 100_000), number(args[3], 1, 1_000_000_000))
		done(err)
		fmt.Printf("answers %d\nbytes %d\nsum %d\n", all.answers, all.bytes, all.sum)
	case command == "json" && n == 5:
		all, err := tradeAll(address, args[2], number(args[3], 1, 10_000), number(args[4], 1, 1_000_000))
		done(err)
		fmt.Printf("orders %d\nlines %d\ncents %d\nmissing %d\nfailed %d\nsent %d\ncheck %d\n",
			all.orders, all.lines, all.cents, all.missing, all.failed, all.bytes, all.check)
	case command == "download" && (n == 2 || n == 3):
		out := ""
		if n == 3 {
			out = args[2]
		}
		all, err := download(address, out)
		done(err)
		fmt.Printf("bytes %d\n", all)
	case command == "upload" && n == 3:
		found, err := upload(address, args[2])
		done(err)
		fmt.Printf("bytes %d\ncheck %d\n", found.Bytes, found.Check)
	case command == "parts" && n == 4:
		found, err := uploadParts(address, args[2], number(args[3], 1, 1_000_000))
		done(err)
		fmt.Printf("parts %d\nbytes %d\ncheck %d\n", found.Parts, found.Bytes, found.Check)
	case command == "limit" && n == 5:
		all, err := limitAll(address, args[2], number(args[3], 1, 10_000), number(args[4], 1, 1_000_000_000))
		done(err)
		fmt.Printf("answers %d\nbytes %d\nsum %d\ncut %d\n", all.answers, all.bytes, all.sum, all.cut)
	case command == "rate" && (n == 6 || n == 7):
		tasks := number(args[4], 1, 10_000)
		transport := transportOf(0, tasks)
		if n == 7 {
			pem, err := os.ReadFile(args[6])
			done(err)
			roots := x509.NewCertPool()
			if !roots.AppendCertsFromPEM(pem) {
				fail(1, "http_client: no root in the file")
			}
			transport.TLSClientConfig = &tls.Config{RootCAs: roots}
		}
		calls, err := rate(transport, address, number(args[2], 1, 1_000_000), number(args[3], 1, 3600), tasks, args[5])
		done(err)
		fmt.Printf("calls %d\n", calls)
	default:
		fail(2, usage)
	}
}
