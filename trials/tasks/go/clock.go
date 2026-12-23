package main

import (
	"context"
	"time"
)

// delayMany is `delay-many`: count goroutines that wait two seconds, all at the same time.
func delayMany(count, rounds int64) int64 {
	var sum int64
	for range rounds {
		sum += allOf(count, func(place int64) int64 {
			time.Sleep(2 * time.Second)
			return small(place)
		})
	}
	return sum
}

// delayShort is `delay-short`: count goroutines that each wait a millisecond rounds times.
func delayShort(count, rounds int64) int64 {
	return allOf(count, func(int64) int64 {
		var ticked int64
		for range rounds {
			time.Sleep(time.Millisecond)
			ticked++
		}
		return ticked
	})
}

// askWithLimit asks once and waits a second at most.
func askWithLimit(ask chan<- int64, given <-chan int64, x int64) (int64, bool) {
	ask <- x
	limit, cancel := context.WithTimeout(context.Background(), time.Second)
	defer cancel()
	select {
	case got := <-given:
		return got, true
	case <-limit.Done():
		return 0, false
	}
}

// timeouts is `timeout`: `ping-pong`, each answer waited for a second at most, which none takes.
func timeouts(count, rounds int64) int64 {
	return allOf(count, func(place int64) int64 {
		asked, given := make(chan int64, 1), make(chan int64, 1)
		go answers(asked, given)
		defer close(asked)
		x := place
		for range rounds {
			got, inTime := askWithLimit(asked, given, x)
			if !inTime {
				return -1
			}
			x = got
		}
		return x
	})
}

// cancels is `cancel`: count goroutines that would wait an hour, cancelled together.
func cancels(count, rounds int64) int64 {
	var sum int64
	for range rounds {
		stop, cancel := context.WithCancel(context.Background())
		ended := make(chan int64, count)
		for i := range count {
			go func() {
				select {
				case <-time.After(time.Hour):
					ended <- -1
				case <-stop.Done():
					ended <- small(i)
				}
			}()
		}
		cancel()
		for range count {
			sum += <-ended
		}
	}
	return sum
}
