package main

import "sync"

// small is a small piece of work: a number from 0 to 1023 for a place.
func small(place int64) int64 {
	return int64(mixed(uint64(place)) & 1023)
}

// computed is a long one: so many steps, each of which needs the one before.
func computed(place, steps int64) int64 {
	x := uint64(place)
	for range steps {
		x = mixed(x)
	}
	return int64(x & 1023)
}

// runEach is `run`: a function given to another goroutine and waited for, one after another.
func runEach(count, rounds int64) int64 {
	var sum int64
	for i := range count * rounds {
		answer := make(chan int64, 1)
		go func() { answer <- small(i) }()
		sum += <-answer
	}
	return sum
}

// allOf runs work for each place at once and adds up what each gave, once all have ended.
func allOf(count int64, work func(place int64) int64) int64 {
	got := make([]int64, count)
	var group sync.WaitGroup
	for i := range count {
		group.Go(func() { got[i] = work(i) })
	}
	group.Wait()
	var sum int64
	for _, one := range got {
		sum += one
	}
	return sum
}

// runAll is `run-all`: count pieces of about a millisecond each, all started at once.
const pieceSteps = 300_000

func runAll(count, rounds int64) int64 {
	var sum int64
	for round := range rounds {
		sum += allOf(count, func(place int64) int64 { return computed(round*count+place, pieceSteps) })
	}
	return sum
}

// startMany is `start-many`: count goroutines alive at once, each waiting for its item, which come when all have started.
func startMany(count, rounds int64) int64 {
	var sum int64
	for range rounds {
		items := make(chan int64, 100)
		got := make([]int64, count)
		var group sync.WaitGroup
		for i := range count {
			group.Go(func() { got[i] = small(<-items) })
		}
		for i := range count {
			items <- i
		}
		group.Wait()
		for _, one := range got {
			sum += one
		}
	}
	return sum
}

func trees(count, rounds int64) int64 {
	var sum int64
	for range rounds {
		c := make(chan int)
		go skynet(c, 0, int(count), 10)
		sum += int64(<-c)
	}
	return sum
}

// step is a function of the language, since none of Go's is marked as one that may wait.
func step(x uint64, i int64) uint64 {
	return x*6_364_136_223_846_793_005 + uint64(i)
}

// calls is `call`: a function that never waits, though it might.
func calls(count, rounds int64) int64 {
	x := uint64(1)
	for i := range count * rounds {
		x = step(x, i)
	}
	return int64(x >> 1)
}

// groups is `group`: count goroutines, of which a thousand run at once at most, each of which hands on its answer.
const mostAtOnce = 1000

func groups(count, rounds int64) int64 {
	var sum int64
	for range rounds {
		answers := make(chan int64, 100)
		go func() {
			room := make(chan struct{}, mostAtOnce)
			var group sync.WaitGroup
			for i := range count {
				room <- struct{}{}
				group.Go(func() {
					answers <- small(i)
					<-room
				})
			}
			group.Wait()
			close(answers)
		}()
		for answer := range answers {
			sum += answer
		}
	}
	return sum
}

// firstOfAll is `when-any`: count goroutines that end one after another, the first to end taken each time. Go has no
// call for it: each hands on its answer as it ends.
func firstOfAll(count, rounds int64) int64 {
	var sum int64
	for range rounds {
		items := make(chan int64, 1)
		ended := make(chan int64, count)
		for range count {
			go func() { ended <- small(<-items) }()
		}
		go func() {
			for i := range count {
				items <- i
			}
		}()
		for range count {
			sum += <-ended
		}
	}
	return sum
}
