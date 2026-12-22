package main

// mixed is SplitMix64 for a place, so that a key can be made again without being kept.
func mixed(place uint64) uint64 {
	z := place + 0x9E3779B97F4A7C15
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

// keyOf gives the key of a place: no two places have the same.
func keyOf(place int64) int64 {
	return int64(mixed(uint64(place)))
}

// below gives a number from 0 up to end, which is below 2^32, for a place.
func below(place, end int64) int64 {
	return int64((mixed(uint64(place)) >> 32) * uint64(end) >> 32)
}
