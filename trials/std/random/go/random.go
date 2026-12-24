// `random` in Go, on `math/rand/v2` and `crypto/rand` (choice 4318). See ../sg/random.sg for the ways of using it and
// what it prints. The generator with a seed is PCG, and for bytes ChaCha8, the only one of the two that fills a buffer;
// where no seed is asked for (`mixed`) it is the one of the package, which the system seeds.
package main

import (
	crand "crypto/rand"
	"encoding/hex"
	"fmt"
	"math"
	"math/big"
	"math/bits"
	"math/rand/v2"
	"os"
	"strconv"
)

const usage = "usage: random numbers COUNT | mixed COUNT | range COUNT thousand|wide | fill MEGABYTES PIECE | doubles COUNT | pi COUNT | shuffle ITEMS TIMES | tokens COUNT BYTES | codes COUNT 6|12"

// Just past a power of two.
const wide = 1<<62 + 1

func seeded() *rand.Rand {
	return rand.New(rand.NewPCG(1, 2))
}

func numbers(count int64) {
	random := seeded()
	var ones int64
	for range count {
		ones += int64(bits.OnesCount64(random.Uint64()))
	}
	off := ones - 32*count
	fmt.Printf("numbers %d\nbits near half %t\n", count, off*off <= 36*16*count)
}

func mixed(count int64) {
	var eyes, hits, heads int64
	for range count {
		eyes += int64(rand.IntN(6) + 1)
		if rand.Float64() < 0.25 {
			hits++
		}
		if rand.IntN(2) == 1 {
			heads++
		}
	}
	offEyes, offHits, offHeads := 2*eyes-7*count, 4*hits-count, 2*heads-count
	fmt.Printf("rounds %d\ndice near %t\nhits near %t\nheads near %t\n", count,
		offEyes*offEyes <= 420*count, offHits*offHits <= 108*count, offHeads*offHeads <= 36*count)
}

func near(bars []int64, expected int64) bool {
	for _, bar := range bars {
		off := bar - expected
		if off*off > 36*expected+36 {
			return false
		}
	}
	return true
}

func ranged(count int64, far bool) {
	random := seeded()
	var bars [1000]int64
	if far {
		for range count {
			bars[random.Int64N(wide)/(wide/1000+1)]++
		}
	} else {
		for range count {
			bars[random.IntN(1000)]++
		}
	}
	fmt.Printf("numbers %d\nbars 1000\nevery bar near %t\n", count, near(bars[:], count/1000))
}

func fill(megabytes int64, piece int) {
	random := rand.NewChaCha8([32]byte{1})
	buffer := make([]byte, piece)
	rounds := megabytes * 1048576 / int64(piece)
	var sum, seen int64
	for range rounds {
		random.Read(buffer)
		for at := 0; at < piece; at += 64 {
			sum += int64(buffer[at])
			seen++
		}
	}
	off := 2*sum - 255*seen
	fmt.Printf("bytes %d\nmean near %t\n", rounds*int64(piece), off*off <= 786420*seen)
}

func doubles(count int64) {
	random := seeded()
	sum := 0.0
	for range count {
		sum += random.Float64()
	}
	off := sum - float64(count)/2
	fmt.Printf("numbers %d\nmean near %t\n", count, off*off <= 3*float64(count))
}

func pi(count int64) {
	random := seeded()
	var inside int64
	for range count {
		x, y := random.Float64(), random.Float64()
		if x*x+y*y < 1 {
			inside++
		}
	}
	off := float64(inside) - math.Pi/4*float64(count)
	fmt.Printf("points %d\ninside near %t\n", count, off*off <= 6.0677*float64(count))
}

func shuffle(count int32, times int64) {
	random := seeded()
	items := make([]int32, count)
	for i := range items {
		items[i] = int32(i)
	}
	var sum, stayed int64
	for range times {
		random.Shuffle(len(items), func(i, j int) { items[i], items[j] = items[j], items[i] })
		for i, item := range items {
			sum += int64(item)
			if int(item) == i {
				stayed++
			}
		}
	}
	off := stayed - times
	fmt.Printf("items %d\ntimes %d\nsum %d\nstayed near %t\n", count, times, sum, off*off <= 36*times+36)
}

func tokens(count int64, length int) {
	bytes := make([]byte, length)
	var characters int64
	isHex := true
	for range count {
		crand.Read(bytes)
		text := hex.EncodeToString(bytes)
		characters += int64(len(text))
		for _, c := range []byte(text) {
			if !(c >= '0' && c <= '9' || c >= 'a' && c <= 'f') {
				isHex = false
			}
		}
	}
	fmt.Printf("tokens %d\ncharacters %d\nhex %t\n", count, characters, isHex)
}

func codes(count int64, twelve bool) {
	high := big.NewInt(1_000_000)
	if twelve {
		high = big.NewInt(1_000_000_000_000)
	}
	first := high.Int64() / 10
	var bars [10]int64
	for range count {
		code, err := crand.Int(crand.Reader, high)
		if err != nil {
			panic(err)
		}
		bars[code.Int64()/first]++
	}
	fmt.Printf("codes %d\nevery first digit near %t\n", count, near(bars[:], count/10))
}

func main() {
	args := os.Args[1:]
	number := func(at int) int64 {
		if at < len(args) {
			if value, err := strconv.ParseInt(args[at], 10, 64); err == nil {
				return value
			}
		}
		return -1
	}
	count, second, known := number(1), number(2), false
	if count >= 0 && len(args) == 2 {
		run := map[string]func(int64){"numbers": numbers, "mixed": mixed, "doubles": doubles, "pi": pi}[args[0]]
		if run != nil {
			known = true
			run(count)
		}
	} else if count >= 0 && len(args) == 3 {
		known = true
		switch {
		case args[0] == "range" && (args[2] == "thousand" || args[2] == "wide"):
			ranged(count, args[2] == "wide")
		case args[0] == "fill" && second > 0 && 1048576%second == 0:
			fill(count, int(second))
		case args[0] == "shuffle" && count <= math.MaxInt32 && second >= 0:
			shuffle(int32(count), second)
		case args[0] == "tokens" && second > 0 && second <= 1024:
			tokens(count, int(second))
		case args[0] == "codes" && (second == 6 || second == 12):
			codes(count, second == 12)
		default:
			known = false
		}
	}
	if !known {
		fmt.Fprintln(os.Stderr, usage)
		os.Exit(2)
	}
}
