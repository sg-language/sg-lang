package main

import ("fmt"; "maps"; "os"; "strconv")

func main() {
	n, _ := strconv.ParseInt(os.Args[2], 10, 64)
	rounds, _ := strconv.ParseInt(os.Args[3], 10, 64)
	var sum int64
	switch os.Args[1] {
	case "set":
		items := map[int64]struct{}{}
		for i := int64(0); i < n; i++ { items[i*7] = struct{}{} }
		for r := int64(0); r < rounds; r++ { copy := maps.Clone(items); if _, ok := copy[0]; ok { sum += int64(len(copy)) } }
	case "map", "few":
		items := map[int64]int64{}
		m := n
		if os.Args[1] == "few" { m = n * 16 }
		for i := int64(0); i < m; i++ { items[i*7] = i }
		for i := n; i < m; i++ { delete(items, i*7) }
		for r := int64(0); r < rounds; r++ { copy := maps.Clone(items); copy[0] = 5; sum += int64(len(copy)) }
	case "place32":
		items := map[int32][4]float64{}
		for i := int64(0); i < n; i++ { f := float64(i); items[int32(i)] = [4]float64{f, f, f, f} }
		for r := int64(0); r < rounds; r++ { copy := maps.Clone(items); p := copy[0]; p[1] = float64(r % 1000); copy[0] = p; sum += int64(len(copy)) }
	default:
		items := map[string]int64{}
		for i := int64(0); i < n; i++ { items["customer "+strconv.FormatInt(i, 10)] = i }
		for r := int64(0); r < rounds; r++ { copy := maps.Clone(items); copy["customer 0"] = 5; sum += int64(len(copy)) }
	}
	fmt.Println(sum)
}
