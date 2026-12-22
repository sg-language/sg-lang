package main

import (
	"bufio"
	"fmt"
	"io"
	"maps"
	"os"
	"strconv"
	"strings"
)

// A service that lives long, told on its input what to do; ../sg/sessions.sg says the words.

type session struct {
	user     string
	seen     int64
	requests int64
}

type item struct {
	id    int64
	name  string
	cents int64
}

type crowd struct {
	sessions  int64
	scattered bool
}

// used gives the session of a group that is used in a turn.
func (c crowd) used(group, turn int64) int64 {
	if c.scattered {
		return group*10 + below(group+turn*c.sessions, 10)
	}
	return (9-turn%10)*(c.sessions/10) + group
}

func (c crowd) isUsed(place, turn int64) bool {
	group := place % (c.sessions / 10)
	if c.scattered {
		group = place / 10
	}
	return c.used(group, turn) == place
}

// begun gives the turn in which the session that has this place in turn began: one that was used was kept.
func (c crowd) begun(place, turn int64) int64 {
	for turn > 0 && c.isUsed(place, turn-1) {
		turn--
	}
	return turn
}

// token gives what names a session, which nobody can guess: 32 digits.
func (c crowd) token(place, begun int64) string {
	number := uint64(place + begun*c.sessions)
	return fmt.Sprintf("%016x%016x", mixed(number), mixed(number^0x8000000000000000))
}

type service struct {
	sessions map[string]*session
	// Counts what happens, in place of a clock.
	now int64
}

func (s *service) fill(c crowd, turn int64) {
	for place := range c.sessions {
		s.now++
		if c.begun(place, turn) == turn {
			user := "user" + strconv.FormatInt(place+turn*c.sessions, 10) + "@example.com"
			s.sessions[c.token(place, turn)] = &session{user: user, seen: s.now}
		}
	}
}

// answer gives the answer to a request, as JSON, and false when nobody knows its session.
func (s *service) answer(request string) (string, bool) {
	token, count := "", int64(0)
	for line := range strings.SplitSeq(request, "\r\n") {
		if asked, found := strings.CutPrefix(line, "GET /api/items?count="); found {
			number, _, _ := strings.Cut(asked, " ")
			count, _ = strconv.ParseInt(number, 10, 64)
		} else if named, found := strings.CutPrefix(line, "Cookie: session="); found {
			token = named
		}
	}
	known, found := s.sessions[token]
	if !found {
		return "", false
	}
	known.seen = s.now
	known.requests++
	var items []item
	for i := range count {
		id := below(s.now*31+i, 1_000_000)
		items = append(items, item{id: id, name: "item " + strconv.FormatInt(id, 10) + " of " + known.user, cents: id * 7})
	}
	text := []byte(`{"items":[`)
	for i, item := range items {
		if i > 0 {
			text = append(text, ',')
		}
		text = append(text, `{"id":`...)
		text = strconv.AppendInt(text, item.id, 10)
		text = append(text, `,"name":"`...)
		text = append(text, item.name...)
		text = append(text, `","cents":`...)
		text = strconv.AppendInt(text, item.cents, 10)
		text = append(text, '}')
	}
	return string(append(text, "]}"...)), true
}

// expire lets go of the sessions last seen before since, and says how many they were.
func (s *service) expire(since int64) int {
	before := len(s.sessions)
	maps.DeleteFunc(s.sessions, func(_ string, session *session) bool { return session.seen < since })
	return before - len(s.sessions)
}

// wanted gives how many items a request asks for: ten, a thousand once in a hundred, twenty thousand once in
// ten thousand.
func wanted(request int64) int64 {
	if request%10_000 == 9_999 {
		return 20_000
	}
	if request%100 == 99 {
		return 1_000
	}
	return 10
}

func live(in io.Reader, c crowd, requests int64) error {
	service := service{sessions: make(map[string]*session)}
	groups := c.sessions / 10
	turn, since := int64(0), int64(0)
	fmt.Println("ready")
	words := bufio.NewScanner(in)
	for words.Scan() {
		switch word := words.Text(); word {
		case "fill":
			service.fill(c, turn)
			fmt.Printf("%d sessions\n", len(service.sessions))
		case "serve":
			since = service.now + 1
			bytes, unknown := 0, 0
			for i := range requests {
				service.now++
				place := c.used(i*7_919%groups, turn)
				request := "GET /api/items?count=" + strconv.FormatInt(wanted(i), 10) +
					" HTTP/1.1\r\nHost: shop.example.com\r\nAccept: application/json\r\nCookie: session=" +
					c.token(place, c.begun(place, turn)) + "\r\n\r\n"
				if answer, known := service.answer(request); known {
					bytes += len(answer)
				} else {
					unknown++
				}
			}
			fmt.Printf("%d bytes, %d unknown\n", bytes, unknown)
		case "expire":
			gone := service.expire(since)
			turn++
			fmt.Printf("%d gone, %d left\n", gone, len(service.sessions))
		default:
			fmt.Fprintln(os.Stderr, "core: no such word:", word)
			os.Exit(2)
		}
	}
	return words.Err()
}
