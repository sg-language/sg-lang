package main

import (
	"cmp"
	"slices"
)

func told(items []int64) int64 {
	sum := int64(0)
	for at := 0; at < len(items); at += len(items)/9 + 1 {
		sum = sum*31 + items[at]
	}
	return sum
}

func sortNumbers(count, rounds int64) int64 {
	sum := int64(0)
	for round := range rounds {
		var items []int64
		for i := range count {
			items = append(items, keyOf(round*count+i))
		}
		slices.Sort(items)
		sum += told(items)
	}
	return sum
}

func sortSorted(count, rounds int64) int64 {
	items := filled(count)
	sum := int64(0)
	for round := range rounds {
		items[0] = -round
		slices.Sort(items)
		sum += told(items)
	}
	return sum
}

func sortTexts(count, rounds int64) int64 {
	from := names(count)
	sum := int64(0)
	for round := range rounds {
		var items []string
		for _, name := range from {
			items = append(items, name)
		}
		slices.Sort(items)
		for _, item := range []string{items[round%count], items[count/2]} {
			sum += int64(item[len(item)-1])
		}
	}
	return sum
}

type record struct {
	key      int64
	amount   float64
	customer int32
	status   int32
}

func byKey(a, b record) int { return cmp.Compare(a.key, b.key) }

func sortRecords(count, rounds int64) int64 {
	sum := int64(0)
	for round := range rounds {
		var items []record
		for i := range count {
			items = append(items, record{key: keyOf(round*count + i), amount: 1.5, customer: int32(i % 1000), status: 1})
		}
		slices.SortFunc(items, byKey)
		sum += int64(items[0].customer) + int64(items[count/2].customer) + int64(items[count-1].customer)
	}
	return sum
}

func sortNearlySorted(count, rounds int64) int64 {
	sum := int64(0)
	for round := range rounds {
		var items []record
		for i := range count {
			key := i * 2
			if i%100 == 50 {
				key = below(round*count+i, count)*2 + 1
			}
			items = append(items, record{key: key*1000 + i%1000, amount: 1.5, customer: int32(i % 1000), status: 1})
		}
		slices.SortFunc(items, byKey)
		sum += int64(items[count/3].customer) + int64(items[count/2].customer) + int64(items[count-1].customer)
	}
	return sum
}
