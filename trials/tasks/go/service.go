package main

import (
	"context"
	"fmt"
	"os"
	"slices"
	"sync"
	"time"
)

// A service asked at a steady rate, as ../sg/service.sg says. A goroutine that computes for long gives up its processor
// by itself, so nothing is given to another: that is how Go is written.

const (
	longSteps  = 1_500_000
	shortSteps = 60_000
)

type answered struct {
	value int64
	took  time.Duration
}

type sessionStore struct {
	sync.Mutex
	all map[int64]*session
}

func (sessions *sessionStore) ask(place int64) int64 {
	key := keyOf(below(place, manySessions))
	sessions.Lock()
	defer sessions.Unlock()
	session := sessions.all[key]
	session.asked++
	return session.user
}

func answersOne(place int64, long bool, due time.Time, sessions *sessionStore) answered {
	value := sessions.ask(place)
	limit, cancel := context.WithTimeout(context.Background(), time.Second)
	defer cancel()
	select {
	case <-time.After(time.Millisecond):
	case <-limit.Done():
		value = -1
	}
	if !long {
		value += computed(place, shortSteps)
	} else if place%10 == 0 {
		value += computed(place, longSteps)
	}
	return answered{value, time.Since(due)}
}

func asksSteadily(rate, count int64, long bool, out chan<- answered) {
	sessions := &sessionStore{all: newSessions()}
	var group sync.WaitGroup
	start := time.Now()
	for asked := int64(0); asked < count; {
		gone := int64(time.Since(start))
		for asked < count && asked*int64(time.Second)/rate <= gone {
			place, due := asked, start.Add(time.Duration(asked*int64(time.Second)/rate))
			group.Go(func() { out <- answersOne(place, long, due, sessions) })
			asked++
		}
		time.Sleep(time.Millisecond)
	}
	group.Wait()
	close(out)
}

func service(rate, count int64, long bool) {
	out := make(chan answered, 1000)
	go asksSteadily(rate, count, long, out)
	var sum int64
	var took []time.Duration
	for one := range out {
		sum += one.value
		took = append(took, one.took)
	}
	slices.Sort(took)
	fmt.Printf("%d answers, %d\n", len(took), sum)
	last := len(took) - 1
	fmt.Fprintf(os.Stderr, "microseconds: middle %d, 99%% %d, 99.9%% %d, most %d\n", took[last/2].Microseconds(),
		took[last*99/100].Microseconds(), took[last*999/1000].Microseconds(), took[last].Microseconds())
}
