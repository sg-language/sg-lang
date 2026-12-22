package main

func mapped(count int64) map[int64]int64 {
	entries := make(map[int64]int64)
	for i := range count {
		entries[keyOf(i)] = i
	}
	return entries
}

func mapAdd(count, rounds int64) int64 {
	sum := int64(0)
	for round := range rounds {
		entries := mapped(count)
		sum += int64(len(entries)) + entries[keyOf(round%count)]
	}
	return sum
}

func mapFind(count, rounds int64) int64 {
	entries := mapped(count)
	sum := int64(0)
	for round := range rounds {
		for i := range count {
			sum += entries[keyOf(i)] ^ round
		}
	}
	return sum
}

func mapMiss(count, rounds int64) int64 {
	entries := mapped(count)
	missing := int64(0)
	for round := range rounds {
		for i := range count {
			if _, found := entries[keyOf((round+1)*count+i)]; !found {
				missing++
			}
		}
	}
	return missing
}

func mapRemove(count, rounds int64) int64 {
	sum := int64(0)
	for range rounds {
		entries := mapped(count)
		for i := range count {
			key := keyOf(i)
			sum += entries[key]
			delete(entries, key)
		}
		sum += int64(len(entries))
	}
	return sum
}

func mapLoop(count, rounds int64) int64 {
	entries := mapped(count)
	sum := int64(0)
	for round := range rounds {
		for _, value := range entries {
			sum += value ^ round
		}
	}
	return sum
}

func mapCount(count, rounds int64) int64 {
	entries := make(map[int64]int64)
	for i := range count * rounds {
		entries[below(i, count)]++
	}
	most := int64(0)
	for _, met := range entries {
		most = max(most, met)
	}
	return int64(len(entries)) + most
}

func mappedTexts(keys []string) map[string]int64 {
	entries := make(map[string]int64)
	for place, key := range keys {
		entries[key] = int64(place)
	}
	return entries
}

func mapAddTexts(count, rounds int64) int64 {
	keys := names(count)
	sum := int64(0)
	for round := range rounds {
		entries := mappedTexts(keys)
		sum += int64(len(entries)) + entries[keys[round%count]]
	}
	return sum
}

func mapFindTexts(count, rounds int64) int64 {
	keys := names(count)
	entries := mappedTexts(keys)
	sum := int64(0)
	for round := range rounds {
		for _, key := range keys {
			sum += entries[key] ^ round
		}
	}
	return sum
}

func setAdd(count, rounds int64) int64 {
	added := int64(0)
	for round := range rounds {
		set := make(map[int64]struct{})
		for i := range count {
			set[below(round*count+i, count/2+1)] = struct{}{}
		}
		added += int64(len(set))
	}
	return added
}
