// `net` in Go, on the package of that name (choice 4400). See ../sg/net.sg for what each command does and prints.
// Go has one way to wait, which holds a goroutine and no thread, so MODE changes nothing here.
package main

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"io"
	"net"
	"net/netip"
	"os"
	"strconv"
	"sync"
	"time"
)

const usage = "usage: net echo MODE SIZE CLIENTS ROUNDS | connect MODE COUNT CLIENTS SIZE | stream MODE MEGABYTES BUFFER | " +
	"both MODE MEGABYTES BUFFER CONNECTIONS | lines MODE FILE | udp MODE SIZE CLIENTS ROUNDS | limit SIZE CLIENTS ROUNDS kept|passed | " +
	"work CLIENTS ROUNDS TURNS | idle CONNECTIONS BYTES | address FILE | print FILE OUT\n       MODE is async or blocking"

const (
	kept   = 30 * time.Second
	passed = 10 * time.Millisecond
)

func fail(code int, args ...any) {
	fmt.Fprintln(os.Stderr, args...)
	os.Exit(code)
}

func number(text string, most int) int {
	n, err := strconv.Atoi(text)
	if err != nil || n < 1 || n > most {
		fail(2, usage)
	}
	return n
}

// What the goroutines of a run found, and the first thing that went wrong in one of them, as `errgroup` keeps it.
type group struct {
	sync.WaitGroup
	sync.Mutex
	bytes, sum, messages, passed int
	err                          error
}

func (g *group) add(bytes, sum, messages, passed int, err error) {
	g.Lock()
	defer g.Unlock()
	g.bytes += bytes
	g.sum += sum
	g.messages += messages
	g.passed += passed
	if g.err == nil {
		g.err = err
	}
}

func (g *group) run(work func() error) {
	g.Go(func() {
		if err := work(); err != nil {
			g.add(0, 0, 0, 0, err)
		}
	})
}

func (g *group) wait() error {
	g.Wait()
	return g.err
}

// Every byte `value`.
func filled(size int, value byte) []byte {
	return bytes.Repeat([]byte{value}, size)
}

// The bytes of `stream` and `both`: byte `i` of the buffer, sent again and again.
func pattern(size int) []byte {
	buffer := make([]byte, size)
	for i := range buffer {
		buffer[i] = byte(i*31 + 7)
	}
	return buffer
}

// ---- echo and connect

func echoBack(conn net.Conn, size, total int) error {
	defer conn.Close()
	buffer := make([]byte, size)
	for left := total; left > 0; {
		n, err := conn.Read(buffer)
		if err != nil {
			return err
		}
		if _, err := conn.Write(buffer[:n]); err != nil {
			return err
		}
		left -= n
	}
	return nil
}

// Takes `connections`, and gives each to a goroutine of its own.
func serve(listener net.Listener, connections int, each func(net.Conn) error) error {
	var serving group
	for range connections {
		conn, err := listener.Accept()
		if err != nil {
			return err
		}
		serving.run(func() error { return each(conn) })
	}
	return serving.wait()
}

// The server on a port of its own: its address, and where it says that it has ended.
func started(connections int, each func(net.Conn) error) (string, chan error, error) {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return "", nil, err
	}
	served := make(chan error, 1)
	go func() { served <- serve(listener, connections, each) }()
	return listener.Addr().String(), served, nil
}

func ask(conn net.Conn, size, rounds int) (int, error) {
	defer conn.Close()
	message, back := filled(size, 7), make([]byte, size)
	sum := 0
	for round := range rounds {
		message[size-1] = byte(round)
		if _, err := conn.Write(message); err != nil {
			return 0, err
		}
		if _, err := io.ReadFull(conn, back); err != nil {
			return 0, err
		}
		sum += int(back[size-1])
	}
	return sum, ended(conn)
}

// The end: the server has let the connection go.
func ended(conn net.Conn) error {
	var more [1]byte
	if _, err := conn.Read(more[:]); err != io.EOF {
		return fmt.Errorf("no end: %v", err)
	}
	return nil
}

// All are open before the first one says a word, so that they are open at once.
func openAll(address string, clients int) ([]net.Conn, error) {
	open := make([]net.Conn, clients)
	for i := range open {
		conn, err := net.Dial("tcp", address)
		if err != nil {
			return nil, err
		}
		open[i] = conn
	}
	return open, nil
}

func echo(size, clients, rounds int) (*group, error) {
	address, served, err := started(clients, func(conn net.Conn) error { return echoBack(conn, size, size*rounds) })
	if err != nil {
		return nil, err
	}
	return askAll(address, served, size, clients, rounds)
}

// `rounds` messages on each of `clients` connections to a server that was started, until it has ended.
func askAll(address string, served chan error, size, clients, rounds int) (*group, error) {
	open, err := openAll(address, clients)
	if err != nil {
		return nil, err
	}
	var asking group
	for _, conn := range open {
		asking.run(func() error {
			sum, err := ask(conn, size, rounds)
			asking.add(size*rounds, sum, rounds, 0, err)
			return nil
		})
	}
	return &asking, errors.Join(asking.wait(), <-served)
}

func connect(count, clients, size int) (*group, error) {
	address, served, err := started(count, func(conn net.Conn) error { return echoBack(conn, size, size) })
	if err != nil {
		return nil, err
	}
	var visiting group
	for i := range clients {
		visiting.run(func() error {
			mine := part(count, clients, i)
			for range mine {
				conn, err := net.Dial("tcp", address)
				if err != nil {
					return err
				}
				if _, err := ask(conn, size, 1); err != nil {
					return err
				}
			}
			visiting.add(mine*size, 0, mine, 0, nil)
			return nil
		})
	}
	return &visiting, errors.Join(visiting.wait(), <-served)
}

// How many of `count` the client `at` of `clients` has.
func part(count, clients, at int) int {
	if at < count%clients {
		return count/clients + 1
	}
	return count / clients
}

// ---- stream and both

func send(conn net.Conn, pieces, size int) error {
	buffer := pattern(size)
	for range pieces {
		if _, err := conn.Write(buffer); err != nil {
			return err
		}
	}
	return conn.(*net.TCPConn).CloseWrite()
}

// What is received to its end, and the sum of every 64th byte of it.
func receive(conn net.Conn, size int) (received, sum int, err error) {
	buffer := make([]byte, size)
	for {
		n, err := conn.Read(buffer)
		for at := (64 - received%64) % 64; at < n; at += 64 {
			sum += int(buffer[at])
		}
		received += n
		if err == io.EOF {
			return received, sum, nil
		}
		if err != nil {
			return 0, 0, err
		}
	}
}

func stream(pieces, size int) (*group, error) {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return nil, err
	}
	var all group
	all.run(func() error {
		conn, err := net.Dial("tcp", listener.Addr().String())
		if err != nil {
			return err
		}
		defer conn.Close()
		return send(conn, pieces, size)
	})
	conn, err := listener.Accept()
	if err != nil {
		return nil, err
	}
	defer conn.Close()
	received, sum, err := receive(conn, size)
	all.add(received, sum, 0, 0, err)
	return &all, all.wait()
}

// One side of a connection: a goroutine of its own sends while this one reads what the other side sends.
func side(conn net.Conn, pieces, size int, all *group) error {
	defer conn.Close()
	sent := make(chan error, 1)
	go func() { sent <- send(conn, pieces, size) }()
	received, sum, err := receive(conn, size)
	all.add(received, sum, 0, 0, err)
	return <-sent
}

func both(pieces, size, connections int) (*group, error) {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return nil, err
	}
	var all group
	for range connections {
		one, err := net.Dial("tcp", listener.Addr().String())
		if err != nil {
			return nil, err
		}
		other, err := listener.Accept()
		if err != nil {
			return nil, err
		}
		all.run(func() error { return side(other, pieces, size, &all) })
		all.run(func() error { return side(one, pieces, size, &all) })
	}
	return &all, all.wait()
}

// ---- lines: the file is read whole first, then sent in pieces of 64 KB.

func lines(path string) (count, length, longest int, err error) {
	text, err := os.ReadFile(path)
	if err != nil {
		return
	}
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return
	}
	var sending group
	sending.run(func() error {
		conn, err := net.Dial("tcp", listener.Addr().String())
		if err != nil {
			return err
		}
		defer conn.Close()
		for len(text) > 0 {
			n, err := conn.Write(text[:min(65536, len(text))])
			if err != nil {
				return err
			}
			text = text[n:]
		}
		return nil
	})
	conn, err := listener.Accept()
	if err != nil {
		return
	}
	defer conn.Close()
	scanner := bufio.NewScanner(conn)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	for scanner.Scan() {
		line := scanner.Bytes()
		count++
		length += len(line)
		longest = max(longest, len(line))
	}
	return count, length, longest, errors.Join(scanner.Err(), sending.wait())
}

// ---- udp: one socket sends each datagram back where it came from.

func bound() (*net.UDPConn, error) {
	return net.ListenUDP("udp", net.UDPAddrFromAddrPort(netip.MustParseAddrPort("127.0.0.1:0")))
}

func serveUDP(socket *net.UDPConn, count, size int) error {
	buffer := make([]byte, size)
	for range count {
		n, from, err := socket.ReadFromUDPAddrPort(buffer)
		if err != nil {
			return err
		}
		if _, err := socket.WriteToUDPAddrPort(buffer[:n], from); err != nil {
			return err
		}
	}
	return nil
}

func askUDP(to netip.AddrPort, size, rounds int) (int, error) {
	socket, err := bound()
	if err != nil {
		return 0, err
	}
	defer socket.Close()
	message, back := filled(size, 7), make([]byte, size)
	sum := 0
	for round := range rounds {
		message[size-1] = byte(round)
		if _, err := socket.WriteToUDPAddrPort(message, to); err != nil {
			return 0, err
		}
		n, _, err := socket.ReadFromUDPAddrPort(back)
		if err != nil {
			return 0, err
		}
		sum += int(back[n-1])
	}
	return sum, nil
}

func udp(size, clients, rounds int) (*group, error) {
	socket, err := bound()
	if err != nil {
		return nil, err
	}
	defer socket.Close()
	served := make(chan error, 1)
	go func() { served <- serveUDP(socket, clients*rounds, size) }()
	to := socket.LocalAddr().(*net.UDPAddr).AddrPort()
	var asking group
	for range clients {
		asking.run(func() error {
			sum, err := askUDP(to, size, rounds)
			asking.add(size*rounds, sum, rounds, 0, err)
			return nil
		})
	}
	return &asking, errors.Join(asking.wait(), <-served)
}

// ---- limit: an echo with a limit of time on each read

// Reads with a limit of its own, as Go's deadline is a moment and not a length of time.
func readWithin(conn net.Conn, buffer []byte, limit time.Duration) (int, error) {
	if err := conn.SetReadDeadline(time.Now().Add(limit)); err != nil {
		return 0, err
	}
	return conn.Read(buffer)
}

func echoWithin(conn net.Conn, size, rounds int, passing bool) error {
	defer conn.Close()
	buffer := make([]byte, size)
	for round := range rounds {
		if passing && round%2 == 1 {
			if _, err := readWithin(conn, buffer, passed); !errors.Is(err, os.ErrDeadlineExceeded) {
				return fmt.Errorf("the limit did not pass: %v", err)
			}
			if _, err := conn.Write([]byte{1}); err != nil {
				return err
			}
			continue
		}
		for left := size; left > 0; {
			n, err := readWithin(conn, buffer[:left], kept)
			if err != nil {
				return err
			}
			if _, err := conn.Write(buffer[:n]); err != nil {
				return err
			}
			left -= n
		}
	}
	return nil
}

func askWithin(conn net.Conn, size, rounds int, passing bool, all *group) error {
	defer conn.Close()
	message, back := filled(size, 7), make([]byte, size)
	sum, messages, asked := 0, 0, 0
	for round := range rounds {
		// Nothing is said in a round whose limit passes: the server asks, with one byte.
		silent, wanted := passing && round%2 == 1, 1
		if !silent {
			wanted = size
			message[size-1] = byte(round)
			if _, err := conn.Write(message); err != nil {
				return err
			}
		}
		for got := 0; got < wanted; {
			n, err := readWithin(conn, back[got:wanted], kept)
			if err != nil {
				return err
			}
			got += n
		}
		if silent {
			asked += int(back[0])
		} else {
			messages++
			sum += int(back[size-1])
		}
	}
	all.add(messages*size, sum, messages, asked, nil)
	return ended(conn)
}

func limit(size, clients, rounds int, passing bool) (*group, error) {
	address, served, err := started(clients, func(conn net.Conn) error { return echoWithin(conn, size, rounds, passing) })
	if err != nil {
		return nil, err
	}
	open, err := openAll(address, clients)
	if err != nil {
		return nil, err
	}
	var asking group
	for _, conn := range open {
		asking.run(func() error { return askWithin(conn, size, rounds, passing, &asking) })
	}
	return &asking, errors.Join(asking.wait(), <-served)
}

// ---- work: an echo whose server computes for each message

const question = 64

// `turns` steps of a xorshift from `seed`, each of which needs the one before it.
func computed(seed byte, turns int) byte {
	value := uint64(seed) | 1
	for range turns {
		value ^= value << 13
		value ^= value >> 7
		value ^= value << 17
	}
	return byte(value >> 56)
}

func workBack(conn net.Conn, rounds, turns int) error {
	defer conn.Close()
	buffer := make([]byte, question)
	for range rounds {
		if _, err := io.ReadFull(conn, buffer); err != nil {
			return err
		}
		buffer[question-1] = computed(buffer[question-1], turns)
		if _, err := conn.Write(buffer); err != nil {
			return err
		}
	}
	return nil
}

func work(clients, rounds, turns int) (*group, error) {
	address, served, err := started(clients, func(conn net.Conn) error { return workBack(conn, rounds, turns) })
	if err != nil {
		return nil, err
	}
	return askAll(address, served, question, clients, rounds)
}

// ---- idle: many connections that say nothing

// What a client asked for, `size` bytes. The buffer is gone before the connection is silent.
func answer(conn net.Conn, size int) error {
	buffer := filled(16384, 7)
	for left := size; left > 0; {
		n, err := conn.Write(buffer[:min(left, len(buffer))])
		if err != nil {
			return err
		}
		left -= n
	}
	return nil
}

// One client: a byte of it is answered, and at the next, when all the others have come, it goes.
func hold(conn net.Conn, size int) error {
	defer conn.Close()
	var asked [1]byte
	if _, err := conn.Read(asked[:]); err != nil {
		return err
	}
	if err := answer(conn, size); err != nil {
		return err
	}
	_, err := conn.Read(asked[:])
	return err
}

func openHeld(address string, count, size int) ([]net.Conn, error) {
	open := make([]net.Conn, 0, count)
	buffer := make([]byte, 16384)
	for range count {
		conn, err := net.Dial("tcp", address)
		if err != nil {
			return nil, err
		}
		if _, err := conn.Write([]byte{1}); err != nil {
			return nil, err
		}
		for got := 0; got < size; {
			n, err := conn.Read(buffer)
			if err != nil {
				return nil, err
			}
			got += n
		}
		open = append(open, conn)
	}
	return open, nil
}

func idle(connections, size int) (*group, error) {
	address, served, err := started(connections, func(conn net.Conn) error { return hold(conn, size) })
	if err != nil {
		return nil, err
	}
	var opening group
	var held [16][]net.Conn
	for i := range held {
		opening.run(func() (err error) {
			held[i], err = openHeld(address, part(connections, len(held), i), size)
			opening.add(len(held[i])*size, 0, len(held[i]), 0, nil)
			return err
		})
	}
	if err := opening.wait(); err != nil {
		return nil, err
	}
	// All of them are open here, and none has anything to say.
	for _, open := range held {
		for _, conn := range open {
			if _, err := conn.Write([]byte{2}); err != nil {
				return nil, err
			}
			if err := ended(conn); err != nil {
				return nil, err
			}
			conn.Close()
		}
	}
	return &opening, <-served
}

// ---- addresses

func addresses(path string) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	text := make([]byte, 0, 64)
	count, v6, ports, characters, invalid := 0, 0, 0, 0, 0
	sum := uint64(0)
	scanner := bufio.NewScanner(file)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	for scanner.Scan() {
		address, err := netip.ParseAddrPort(scanner.Text())
		if err != nil {
			invalid++
			continue
		}
		text = address.AppendTo(text[:0])
		if address.Addr().Is6() {
			v6++
		}
		ports += int(address.Port())
		characters += len(text)
		sum += uint64(text[count%len(text)])
		count++
	}
	if err := scanner.Err(); err != nil {
		return err
	}
	fmt.Printf("addresses %d\nv6 %d\nports %d\ncharacters %d\nsum %d\ninvalid %d\n", count, v6, ports, characters, sum, invalid)
	return nil
}

func printAddresses(path, out string) error {
	file, err := os.Open(path)
	if err != nil {
		return err
	}
	defer file.Close()
	target, err := os.Create(out)
	if err != nil {
		return err
	}
	defer target.Close()
	writer := bufio.NewWriterSize(target, 65536)
	scanner := bufio.NewScanner(file)
	scanner.Buffer(make([]byte, 65536), 1<<30)
	for scanner.Scan() {
		line := writer.AvailableBuffer()
		if address, err := netip.ParseAddrPort(scanner.Text()); err != nil {
			line = append(line, "invalid"...)
		} else {
			line = address.AppendTo(line)
		}
		if _, err := writer.Write(append(line, '\n')); err != nil {
			return err
		}
	}
	return errors.Join(scanner.Err(), writer.Flush())
}

// ---- the command line

func done(all *group, err error) *group {
	if err != nil {
		fail(1, "net:", err)
	}
	return all
}

func main() {
	args := os.Args[1:]
	if len(args) < 2 {
		fail(2, usage)
	}
	command, ways := args[0], args[1] == "async" || args[1] == "blocking"
	switch {
	case command == "address" && len(args) == 2:
		done(nil, addresses(args[1]))
	case command == "print" && len(args) == 3:
		done(nil, printAddresses(args[1], args[2]))
	case command == "limit" && len(args) == 5 && (args[4] == "kept" || args[4] == "passed"):
		clients := number(args[2], 10000)
		all := done(limit(number(args[1], 16777216), clients, number(args[3], 1000000000), args[4] == "passed"))
		fmt.Printf("connections %d\nmessages %d\nbytes %d\nsum %d\npassed %d\n", clients, all.messages, all.bytes, all.sum, all.passed)
	case command == "work" && len(args) == 4:
		clients := number(args[1], 10000)
		all := done(work(clients, number(args[2], 1000000000), number(args[3], 1000000000)))
		fmt.Printf("connections %d\nmessages %d\nbytes %d\nsum %d\n", clients, all.messages, all.bytes, all.sum)
	case command == "idle" && len(args) == 3:
		all := done(idle(number(args[1], 10000), number(args[2], 1000000000)))
		fmt.Printf("connections %d\nbytes %d\n", all.messages, all.bytes)
	case command == "echo" && len(args) == 5 && ways:
		clients := number(args[3], 10000)
		all := done(echo(number(args[2], 16777216), clients, number(args[4], 1000000000)))
		fmt.Printf("connections %d\nmessages %d\nbytes %d\nsum %d\n", clients, all.messages, all.bytes, all.sum)
	case command == "udp" && len(args) == 5 && ways:
		clients := number(args[3], 10000)
		all := done(udp(number(args[2], 8192), clients, number(args[4], 1000000000)))
		fmt.Printf("sockets %d\nmessages %d\nbytes %d\nsum %d\n", clients, all.messages, all.bytes, all.sum)
	case command == "connect" && len(args) == 5 && ways:
		count := number(args[2], 1000000000)
		all := done(connect(count, number(args[3], 1000), number(args[4], 16777216)))
		fmt.Printf("connections %d\nbytes %d\n", count, all.bytes)
	case command == "stream" && len(args) == 4 && ways:
		size := number(args[3], 1048576)
		all := done(stream(number(args[2], 1000000)*1048576/size, size))
		fmt.Printf("bytes %d\nsum %d\n", all.bytes, all.sum)
	case command == "both" && len(args) == 5 && ways:
		size := number(args[3], 1048576)
		all := done(both(number(args[2], 1000000)*1048576/size, size, number(args[4], 1000)))
		fmt.Printf("bytes %d\nsum %d\n", all.bytes, all.sum)
	case command == "lines" && len(args) == 3 && ways:
		count, length, longest, err := lines(args[2])
		done(nil, err)
		fmt.Printf("lines %d\nbytes %d\nlongest %d\n", count, length, longest)
	default:
		fail(2, usage)
	}
}
