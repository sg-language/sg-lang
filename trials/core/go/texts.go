package main

import (
	"fmt"
	"strconv"
	"strings"
)

// names gives texts like `ada.4417.12`, each of its own.
func names(count int64) []string {
	first := []string{"ada", "grace", "linus", "ayşe", "barbara", "zoë", "margaret", "alan"}
	var made []string
	for i := range count {
		key := mixed(uint64(i))
		made = append(made, fmt.Sprintf("%s.%d.%d", first[key%8], key>>40, i))
	}
	return made
}

func wordsWithCommas(count int64) string {
	words := []string{"order", "late", "gift", "café", "leave", "door", "straße", "paid"}
	var text strings.Builder
	for i := range count {
		if i > 0 {
			text.WriteByte(',')
		}
		text.WriteString(words[below(i, 8)])
	}
	return text.String()
}

func textWrite(count, rounds int64) int64 {
	words := []string{"order", "late", "gift", "café"}
	sum := int64(0)
	for range rounds {
		var builder strings.Builder
		for i := range count {
			builder.WriteString(words[i%4])
		}
		text := builder.String()
		sum += int64(len(text)) + int64(text[len(text)/2])
	}
	return sum
}

func textJoin(count, rounds int64) int64 {
	from := names(count)
	sum := int64(0)
	for range rounds {
		for _, name := range from {
			joined := "user:" + name + ":profile"
			sum += int64(len(joined))
		}
	}
	return sum
}

func textFind(count, rounds int64) int64 {
	sought := []string{"missing", "returned", "refused", "delivered", "lost", "draft", "parcel", "closed"}
	text := wordsWithCommas(count) + "," + strings.Join(sought, ",")
	sum := int64(0)
	for round := range rounds {
		sum += int64(strings.Index(text, sought[round%8]))
	}
	return sum
}

func textSplit(count, rounds int64) int64 {
	text := wordsWithCommas(count)
	sum := int64(0)
	for round := range rounds {
		for part := range strings.SplitSeq(text, ",") {
			sum += int64(len(part)) ^ round
		}
	}
	return sum
}

func textReplace(count, rounds int64) int64 {
	text := wordsWithCommas(count)
	sum := int64(0)
	for range rounds {
		changed := strings.ReplaceAll(text, "gift", "present")
		sum += int64(len(changed))
	}
	return sum
}

func textUpper(count, rounds int64) int64 {
	text := strings.ReplaceAll(wordsWithCommas(count), "ß", "s")
	sum := int64(0)
	for range rounds {
		changed := strings.ToUpper(text)
		sum += int64(len(changed)) + int64(changed[len(changed)/2])
	}
	return sum
}

func textCharacters(count, rounds int64) int64 {
	text := wordsWithCommas(count)
	sum := int64(0)
	for round := range rounds {
		for _, character := range text {
			sum += int64(character) ^ round
		}
	}
	return sum
}

func textToNumber(count, rounds int64) int64 {
	var texts []string
	for i := range count {
		texts = append(texts, strconv.FormatInt(keyOf(i)>>(i%60), 10))
	}
	sum := int64(0)
	for round := range rounds {
		for _, text := range texts {
			number, _ := strconv.ParseInt(text, 10, 64)
			sum += number ^ round
		}
	}
	return sum
}

func textFromNumber(count, rounds int64) int64 {
	sum := int64(0)
	var text []byte
	for range rounds {
		for i := range count {
			text = strconv.AppendInt(text[:0], keyOf(i)>>(i%60), 10)
			sum += int64(len(text))
		}
	}
	return sum
}

func textCompare(count, rounds int64) int64 {
	texts := names(count)
	var others []string
	for _, text := range texts {
		// A text of its own, as the other languages' copies are, and not the same bytes.
		others = append(others, strings.Clone(text))
	}
	sum := int64(0)
	for round := range rounds {
		for i := 1; i < len(texts); i++ {
			if texts[i] == others[i] {
				sum += round
			}
			if strings.Compare(texts[i-1], others[i]) < 0 {
				sum++
			}
		}
	}
	return sum
}
