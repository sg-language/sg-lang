package main

import "slices"

func filled(count int64) []int64 {
	var items []int64
	for i := range count {
		items = append(items, i)
	}
	return items
}

func listAdd(count, rounds int64) int64 {
	sum := int64(0)
	for range rounds {
		items := filled(count)
		sum += int64(len(items)) + items[len(items)/2]
	}
	return sum
}

func listRemoveLast(count, rounds int64) int64 {
	sum := int64(0)
	for range rounds {
		items := filled(count)
		for len(items) > 0 {
			sum += items[len(items)-1]
			items = items[:len(items)-1]
		}
	}
	return sum
}

func listInsert(count, rounds int64) int64 {
	sum := int64(0)
	for range rounds {
		var items []int64
		for i := range count {
			items = slices.Insert(items, len(items)/2, i)
		}
		sum += items[0] + items[len(items)/3]
	}
	return sum
}

func listRemoveAt(count, rounds int64) int64 {
	sum := int64(0)
	for round := range rounds {
		items := filled(count)
		for i := range count {
			middle := len(items) / 2
			sum += items[middle] * (i%2 + round%2)
			items = slices.Delete(items, middle, middle+1)
		}
	}
	return sum
}

func listIndex(count, rounds int64) int64 {
	items := filled(count)
	var places []int32
	for i := range count {
		places = append(places, int32(below(i, count)))
	}
	sum := int64(0)
	for round := range rounds {
		for _, place := range places {
			sum += items[place] ^ round
		}
	}
	return sum
}

func listLoop(count, rounds int64) int64 {
	items := filled(count)
	sum := int64(0)
	for round := range rounds {
		for _, item := range items {
			sum += item ^ round
		}
	}
	return sum
}

func listIndexOf(count, rounds int64) int64 {
	items := filled(count)
	sum := int64(0)
	for round := range rounds {
		sum += int64(slices.Index(items, count-1-round%(count/10+1)))
	}
	return sum
}

func listClone(count, rounds int64) int64 {
	items := filled(count)
	sum := int64(0)
	for round := range rounds {
		copied := slices.Clone(items)
		copied[0] = round
		sum += copied[0] + copied[len(copied)/2]
	}
	return sum
}

// A string of Go never changes, so a copy of the list shares the texts.
func listCloneTexts(count, rounds int64) int64 {
	items := names(count)
	sum := int64(0)
	for round := range rounds {
		copied := slices.Clone(items)
		sum += int64(len(copied[round%count]))
	}
	return sum
}
