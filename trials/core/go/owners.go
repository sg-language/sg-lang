package main

type point struct{ x, y int64 }

const kept = 1024

// ownerNew makes values on the heap. Go has one kind of pointer, so sharedNew is the same.
func ownerNew(count, rounds int64) int64 {
	held := make([]*point, kept)
	sum := int64(0)
	for round := range rounds {
		for i := range count {
			made := &point{x: i, y: round}
			sum += made.x ^ made.y
			held[i%kept] = made
		}
	}
	return sum
}

func sharedNew(count, rounds int64) int64 {
	return ownerNew(count, rounds)
}

// sharedShare keeps one more pointer to a value that is there.
func sharedShare(count, rounds int64) int64 {
	var points []*point
	for i := range int64(16) {
		points = append(points, &point{x: i, y: i})
	}
	held := make([]*point, kept)
	sum := int64(0)
	for round := range rounds {
		for i := range count {
			shared := points[(i+round)%16]
			sum += shared.x
			held[i%kept] = shared
		}
	}
	return sum
}
