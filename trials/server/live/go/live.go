// The rooms in Go, on `net/http` of its library: what `../README.md` says every program of this folder does.
//
//	live PORT
//
// A room is written as the hub of `examples/chat` of gorilla/websocket is, which most Go programs of this kind
// follow: each listener has a channel, a message goes into each of them, and a listener whose channel is full is let go.
package main

import (
	"fmt"
	"io"
	"net/http"
	"os"
	"strconv"
	"strings"
	"sync"
	"time"
)

const (
	rooms = 64
	// How many messages a listener may be behind.
	mostBehind  = 16
	mostMessage = 65536
)

type listener struct {
	events chan []byte
	// Ends what is being written to a listener that takes nothing.
	cut func()
}

type room struct {
	sync.Mutex
	listeners map[*listener]struct{}
}

func (r *room) join(l *listener) {
	r.Lock()
	r.listeners[l] = struct{}{}
	r.Unlock()
}

func (r *room) leave(l *listener) {
	r.Lock()
	delete(r.listeners, l)
	r.Unlock()
}

func (r *room) tell(event []byte) {
	r.Lock()
	defer r.Unlock()
	for l := range r.listeners {
		select {
		case l.events <- event:
		default:
			delete(r.listeners, l)
			l.cut()
			close(l.events)
		}
	}
}

// The event a message is sent as: a line of `data: ` for each of its lines.
func eventOf(message []byte) []byte {
	var event strings.Builder
	event.Grow(len(message) + 16)
	for line := range strings.SplitSeq(string(message), "\n") {
		event.WriteString("data: ")
		event.WriteString(line)
		event.WriteByte('\n')
	}
	event.WriteByte('\n')
	return []byte(event.String())
}

type live [rooms]room

func (l *live) of(w http.ResponseWriter, r *http.Request) *room {
	number, err := strconv.Atoi(r.PathValue("room"))
	if err != nil || number < 0 || number >= rooms {
		http.NotFound(w, r)
		return nil
	}
	return &l[number]
}

func (l *live) listen(w http.ResponseWriter, r *http.Request) {
	in := l.of(w, r)
	if in == nil {
		return
	}
	control := http.NewResponseController(w)
	me := &listener{events: make(chan []byte, mostBehind), cut: func() { _ = control.SetWriteDeadline(time.Unix(1, 0)) }}
	in.join(me)
	defer in.leave(me)
	w.Header().Set("Content-Type", "text/event-stream")
	w.Header().Set("Cache-Control", "no-cache")
	w.WriteHeader(http.StatusOK)
	if control.Flush() != nil {
		return
	}
	for {
		select {
		case event, here := <-me.events:
			if !here {
				// The stream is cut, and does not end as a whole one does.
				panic(http.ErrAbortHandler)
			}
			if _, err := w.Write(event); err != nil {
				return
			}
			if control.Flush() != nil {
				return
			}
		case <-r.Context().Done():
			return
		}
	}
}

func (l *live) say(w http.ResponseWriter, r *http.Request) {
	in := l.of(w, r)
	if in == nil {
		return
	}
	message, err := io.ReadAll(http.MaxBytesReader(w, r.Body, mostMessage))
	if err != nil {
		w.WriteHeader(http.StatusRequestEntityTooLarge)
		return
	}
	in.tell(eventOf(message))
	w.WriteHeader(http.StatusNoContent)
}

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: live PORT")
		os.Exit(2)
	}
	all := new(live)
	for i := range all {
		all[i].listeners = make(map[*listener]struct{})
	}
	mux := http.NewServeMux()
	mux.HandleFunc("GET /rooms/{room}", all.listen)
	mux.HandleFunc("POST /rooms/{room}", all.say)
	fmt.Fprintln(os.Stderr, "live:", http.ListenAndServe(":"+os.Args[1], mux))
	os.Exit(1)
}
