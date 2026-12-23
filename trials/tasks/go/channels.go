package main

import "sync"

func answers(asked <-chan int64, given chan<- int64) {
	for x := range asked {
		given <- x + 1
	}
}

func asks(ask chan<- int64, given <-chan int64, first, rounds int64) int64 {
	x := first
	for range rounds {
		ask <- x
		x = <-given
	}
	close(ask)
	return x
}

// pingPong is `ping-pong`: count pairs of goroutines, of which one asks the other rounds times.
func pingPong(count, rounds int64) int64 {
	return allOf(count, func(place int64) int64 {
		asked, given := make(chan int64, 1), make(chan int64, 1)
		go answers(asked, given)
		return asks(asked, given, place, rounds)
	})
}

func sends(out chan<- int64, from, to int64) {
	for i := from; i < to; i++ {
		out <- i
	}
}

func sums(numbers <-chan int64) int64 {
	var sum int64
	for number := range numbers {
		sum += number
	}
	return sum
}

// stream is `stream`: one goroutine sends rounds numbers to another, through a channel with room for count.
func stream(count, rounds int64) int64 {
	numbers := make(chan int64, count)
	go func() {
		sends(numbers, 0, rounds)
		close(numbers)
	}()
	return sums(numbers)
}

// manySenders is `many-senders`: count goroutines send rounds numbers each to one.
func manySenders(count, rounds int64) int64 {
	numbers := make(chan int64, 100)
	var group sync.WaitGroup
	for i := range count {
		group.Go(func() { sends(numbers, i*rounds, (i+1)*rounds) })
	}
	go func() {
		group.Wait()
		close(numbers)
	}()
	return sums(numbers)
}

// workers is `workers`: one goroutine sends rounds jobs, which count goroutines take from one channel.
func workers(count, rounds int64) int64 {
	jobs := make(chan int64, 100)
	go func() {
		sends(jobs, 0, rounds)
		close(jobs)
	}()
	return allOf(count, func(int64) int64 {
		var sum int64
		for job := range jobs {
			sum += small(job)
		}
		return sum
	})
}

// selects is `select`: one goroutine receives from two channels at once, each with room for count and a sender of
// rounds numbers.
func selects(count, rounds int64) int64 {
	left, right := make(chan int64, count), make(chan int64, count)
	for _, out := range []chan int64{left, right} {
		go func() {
			sends(out, 0, rounds)
			close(out)
		}()
	}
	var sum int64
	for left != nil || right != nil {
		select {
		case x, more := <-left:
			if !more {
				left = nil
				continue
			}
			sum += x
		case x, more := <-right:
			if !more {
				right = nil
				continue
			}
			sum += 2 * x
		}
	}
	return sum
}
