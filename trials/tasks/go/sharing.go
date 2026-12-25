package main

import (
	"sync"
	"sync/atomic"
)

type lockedTotal struct {
	sync.Mutex
	total int64
}

// lockAlone is `lock-alone`: a lock nobody else wants.
func lockAlone(count, rounds int64) int64 {
	var lock sync.Mutex
	var total uint64
	for i := range count * rounds {
		lock.Lock()
		total = total*3 + uint64(i)
		lock.Unlock()
	}
	lock.Lock()
	defer lock.Unlock()
	return int64(total >> 1)
}

// lockShared is `lock-shared`: count goroutines add rounds numbers each to one total.
func lockShared(count, rounds int64) int64 {
	var shared lockedTotal
	var group sync.WaitGroup
	for i := range count {
		group.Go(func() {
			for n := i * rounds; n < (i+1)*rounds; n++ {
				shared.Lock()
				shared.total += n & 1023
				shared.Unlock()
			}
		})
	}
	group.Wait()
	return shared.total
}

// lockWorkSteps take 50 to 75 nanoseconds.
const lockWorkSteps = 25

// worked takes so many steps from a number, each of which needs the one before.
func worked(from uint64, steps int) uint64 {
	for range steps {
		from = mixed(from)
	}
	return from
}

// lockWork is `lock-work`: count goroutines work for a moment, then take one lock and work as long on the number under
// it, rounds times each.
func lockWork(count, rounds int64) int64 {
	var lock sync.Mutex
	var total uint64
	sum := allOf(count, func(place int64) int64 {
		own := uint64(place)
		for range rounds {
			own = worked(own, lockWorkSteps)
			lock.Lock()
			total = worked(total, lockWorkSteps)
			lock.Unlock()
		}
		return int64(own & 1023)
	})
	return sum + int64(total>>2)
}

const manySessions = 100_000

type session struct {
	user  int64
	asked int64
}

func newSessions() map[int64]*session {
	sessions := make(map[int64]*session)
	for i := range int64(manySessions) {
		sessions[keyOf(i)] = &session{user: i}
	}
	return sessions
}

// lockMap is `lock-map`: count goroutines look sessions up in one map of 100,000, rounds times each; every tenth time
// one is changed.
func lockMap(count, rounds int64) int64 {
	var lock sync.RWMutex
	sessions := newSessions()
	sum := allOf(count, func(place int64) int64 {
		var sum int64
		for i := place * rounds; i < (place+1)*rounds; i++ {
			key := keyOf(below(i, manySessions))
			if i%10 == 0 {
				lock.Lock()
				sessions[key].asked++
				lock.Unlock()
			} else {
				lock.RLock()
				sum += sessions[key].user
				lock.RUnlock()
			}
		}
		return sum
	})
	for _, session := range sessions {
		sum += session.asked
	}
	return sum
}

// atomicShared is `atomic-shared`: count goroutines add to one number rounds times each.
func atomicShared(count, rounds int64) int64 {
	var total atomic.Int64
	var group sync.WaitGroup
	for range count {
		group.Go(func() {
			for range rounds {
				total.Add(1)
			}
		})
	}
	group.Wait()
	return total.Load()
}

// lockWhen is `lock-when`: a slice with room for count under a lock; one goroutine puts rounds numbers in and waits
// while it is full, the other takes them out and waits while it is empty.
func lockWhen(count, rounds int64) int64 {
	var lock sync.Mutex
	filled, emptied := sync.NewCond(&lock), sync.NewCond(&lock)
	var items []int64
	go func() {
		for i := range rounds {
			lock.Lock()
			for int64(len(items)) == count {
				emptied.Wait()
			}
			items = append(items, i)
			lock.Unlock()
			filled.Signal()
		}
	}()
	var sum int64
	for range rounds {
		lock.Lock()
		for len(items) == 0 {
			filled.Wait()
		}
		sum += items[len(items)-1]
		items = items[:len(items)-1]
		lock.Unlock()
		emptied.Signal()
	}
	return sum
}
