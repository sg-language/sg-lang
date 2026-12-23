package main

// `tree`: the function of https://github.com/atemerev/skynet (go/skynet.go), not a character changed.
//
// The MIT License (MIT), Copyright (c) 2022 Alexander Temerev and contributors; the text of the licence is in LICENSE-skynet.

func skynet(c chan int, num int, size int, div int) {
	if size == 1 {
		c <- num
		return
	}

	rc := make(chan int)
	var sum int
	for i := 0; i < div; i++ {
		subNum := num + i*(size/div)
		go skynet(rc, subNum, size/div, div)
	}
	for i := 0; i < div; i++ {
		sum += <-rc
	}
	c <- sum
}
