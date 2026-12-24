// `log` in Go (choice 4319). See ../sg/log.sg for the ways of using it and what it prints. A line is made with
// `LogAttrs` of `log/slog`, or with the typed fields of `zap` where it is built with the tag `zap`: a message that is
// always the same, and the values beside it. So a line of text says `request took` with `request=12 ms=84` after it
// where SG's says `request 12 took 84 ms`. What writes the lines is in with_slog.go and with_zap.go.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
	"sync"
)

const usage = "usage: log lines COUNT short|long | off COUNT program|category | tasks COUNT TASKS | fields COUNT short|long | context COUNT ten|two"

func agents(longer bool) []string {
	if longer {
		return []string{
			"Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0 \"Şirket Tarayıcısı\"\tsürüm 4.1 (kurumsal; İstanbul)",
			"Mozilla/5.0 (Linux; Android 16; SM-S938B Build/BP2A.250605.031; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/143.0.7499.52 Mobile Safari/537.36 \"買い物\"\tアプリ 12.4.1",
			"Mozilla/5.0 (iPhone; CPU iPhone OS 26_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 \"Épicerie du marché\"\tversion 7.3 (build 2291; fr_FR; scale 3.00)",
			"Mozilla/5.0 (compatible; \"Жучок\"\t2.1; +https://bot.example.com/about; crawl-delay 10; contact robots@example.com) AppleWebKit/537.36 (KHTML, like Gecko; HeadlessChrome/143.0.0.0)",
		}
	}
	return []string{"curl/8.9", "okhttp/4.12", "Go-http-client/2.0", "node"}
}

func paths(longer bool) []string {
	if longer {
		return []string{
			"/search?q=%C3%A7ay+barda%C4%9F%C4%B1&sort=price&from=0&to=2500&colour=blue&colour=green&size=small&size=large&seller=all&in_stock=true&shipping=free&view=grid&page=17&per_page=48&ref=campaign-2026-12",
			"/api/v2/shops/istanbul-kadikoy/products/1842/reviews?include=author%2Cphotos%2Canswers&rating=4%2C5&language=tr%2Cen&sort=newest&cursor=eyJpZCI6MTg0MiwidCI6MTc5ODExNjgyOH0%3D&limit=50&fields=title%2Ctext",
			"/files/2026/12/24/exports/orders-2026-12-01-to-2026-12-24-all-branches-with-returns-and-discounts.csv?signature=2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae&expires=1798203600&download=1",
			"/login?next=%2Faccount%2Forders%2F1842%3Ftab%3Dinvoices%26print%3D1&error=session_expired&locale=tr-TR&utm_source=newsletter&utm_medium=email&utm_campaign=yeni-y%C4%B1l&utm_content=button-2&device=4f53cda18c2b",
		}
	}
	return []string{"/", "/orders/1842", "/products?page=2", "/basket"}
}

func lines(log logger, count int64) {
	for i := range count {
		log.took(i, i*7%1000)
	}
	fmt.Printf("lines %d\n", count)
}

func longLines(log logger, count int64) {
	names := agents(true)
	for i := range count {
		log.from(i, names[i%4])
	}
	fmt.Printf("lines %d\n", count)
}

func off(log logger, count int64) {
	var sum int64
	for i := range count {
		log.looked(i, i*7%1000)
		sum += i * 7 % 1000
	}
	fmt.Printf("lines 0 of %d\nsum %d\n", count, sum)
}

// What a line that looks for a mistake says: all of an order. It makes its text when it is asked for it, which is how
// both libraries leave out the work of a line that is not written.
type order struct {
	items []string
	times int64
}

func (o *order) described() string {
	o.times++
	return strings.Join(o.items, ", ")
}

func offCategory(log logger, count int64) {
	given := &order{items: paths(true)}
	var sum int64
	for i := range count {
		log.has(i, given)
		sum += i * 7 % 1000
	}
	fmt.Printf("lines 0 of %d\ndescribed %d\nsum %d\n", count, given.times, sum)
}

func tasks(log logger, count, many int64) {
	written := make([]int64, many)
	var group sync.WaitGroup
	for task := range many {
		share := count / many
		if task == many-1 {
			// The last one takes what is left over.
			share = count - count/many*(many-1)
		}
		group.Go(func() {
			for i := range share {
				log.taskTook(task, i, i*7%1000)
			}
			written[task] = share
		})
	}
	group.Wait()
	var sum int64
	for _, share := range written {
		sum += share
	}
	fmt.Printf("lines %d\n", sum)
}

// The ten fields of a line about one request.
type request struct {
	method, path string
	status       int
	ms           float64
	bytes        int64
	client       string
	user         int64
	agent, trace string
	cached       bool
}

func fields(log logger, count int64, longer bool) {
	methods := []string{"GET", "POST", "PUT", "DELETE"}
	allPaths := paths(longer)
	statuses := []int{200, 201, 204, 404}
	clients := []string{"203.0.113.7", "198.51.100.23", "192.0.2.144", "2001:db8::17"}
	allAgents := agents(longer)
	traces := []string{"4bf92f3577b34da6", "00f067aa0ba902b7", "a3ce929d0e0e4736", "53995c3f42cd8ad8"}
	for i := range count {
		at := i % 4
		log.served(&request{
			method: methods[at], path: allPaths[at], status: statuses[at], ms: float64(i*7%1000) + 0.125, bytes: i * 31 % 100_000,
			client: clients[at], user: i % 10_007, agent: allAgents[at], trace: traces[at], cached: i%3 == 0,
		})
	}
	fmt.Printf("lines %d\n", count)
}

func contextOfTwo(log logger, count int64) {
	for range count {
		log.servedPlain()
	}
	fmt.Printf("lines %d\n", count)
}

func main() {
	if len(os.Args) != 4 {
		wrong()
	}
	count, err := strconv.ParseInt(os.Args[2], 10, 64)
	if err != nil || count < 0 {
		wrong()
	}
	way := os.Args[1] + " " + os.Args[3]
	many := int64(-1)
	if os.Args[1] == "tasks" {
		many, _ = strconv.ParseInt(os.Args[3], 10, 64)
	}
	switch {
	case way == "lines short":
		log := newText()
		defer log.end()
		lines(log, count)
	case way == "lines long":
		log := newText()
		defer log.end()
		longLines(log, count)
	case way == "off program":
		log := newText()
		defer log.end()
		off(log, count)
	case way == "off category":
		log := newQuiet()
		defer log.end()
		offCategory(log, count)
	case many > 0 && many <= 1024:
		log := newText()
		defer log.end()
		tasks(log, count, many)
	case way == "fields short" || way == "fields long":
		log := newJSON()
		defer log.end()
		fields(log, count, way == "fields long")
	case way == "context ten":
		log := newJSON().withTen()
		defer log.end()
		lines(log, count)
	case way == "context two":
		log := newJSON().withTwo()
		defer log.end()
		contextOfTwo(log, count)
	default:
		wrong()
	}
}

func wrong() {
	fmt.Fprintln(os.Stderr, usage)
	os.Exit(2)
}
