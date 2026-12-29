# The shop and its customers

How long the customers of [the shop](../README.md) wait, what that costs of the processor and of memory, and whether an order, a payment or a piece of the stock is lost
when many come at once, in SG, Go and Rust (choice 4522). [`load.py`](load.py) starts each server, has [k6](https://github.com/grafana/k6) do what [`visits.js`](visits.js) says, counts the money
in the database afterwards and makes the tables. How anything here is measured is in [How it is measured](../../../benchmarks/method.md). What the shop does under the same customers when something
goes wrong with it is in [The shop when something goes wrong](trouble.md).

**Nothing here has been measured yet.** The cases and both of their inputs were chosen before a number was seen, and the second inputs are not run while SG is mended (choice 4057).

**On this page:** [The visits](#the-visits) · [The cases](#the-cases) · [How they are asked](#how-they-are-asked) · [What is held after each](#what-is-held-after-each) ·
[Which number counts](#which-number-counts) · [Whom it favours](#whom-it-favours)

## The visits

A customer does one thing after another, and waits for each answer before the next: so k6 is given visits, not requests. They come at a steady rate, whether those before them are over or not.
A visit is drawn from the seed and its own number, so that each server is sent the same visits in the same order.

| Visit | Its requests | Of 1,000 requests |
|---|---|---:|
| `look` | Eight, each a list or a search, a product or its stock, or a picture | 735 |
| `fill` | A list, a product, into the cart, two of it, another into the cart, the cart, and out with that or with all | 129 |
| `buy` | A list, a product, into the cart, the cart, the order, the payment, the order again. One in twenty cancels in place of paying | 98 |
| `follow` | The orders, one of them, its invoice, its events, which end at once since it was sent long ago | 8 |
| `wrong` | One that must be refused: an old link, a scanner, a form of another site, JSON that breaks off, an order with no key | 20 |
| `account` | Looks at the account and at the addresses, adds one, changes and deletes it | 6 |
| `admin` | Thirteen of those who run the shop: an order sent, the stock, four reports, what a customer may do and where they are signed in | 2 |
| `ops` | `/health`, `/ready` or `/metrics` | 2 |
| `sign` | Signs in with the password, renews the cookie, signs out | 0.004 |
| `life` | An account opened, renamed, given another password, exported and closed | 0.004 |
| `catalog` | A product put in, changed, given its picture and taken out again | 0.004 |

By what is asked for, that is 55 lists and searches in a hundred, 22 products, 12 of the cart, 5 of orders, 3 pictures, 2 that are refused and 1 of all the rest. Most people look and few buy: of a hundred visits to a shop
[one ends in an order, and in the best fifth of the shops three](https://www.shopify.com/blog/ecommerce-benchmarks). Here it is ten, so that what an order costs is seen. All 50 routes are asked for. The second input has 30 requests about orders in a hundred, as on the day of a sale.

- **A few products are asked for far more often than the rest,** one request in five for one of the first hundredth. So orders meet at the same rows of the stock.
- **One request in 300,000 works on a password.** Argon2 takes 30 ms of a processor for it, whatever the language, and with one core for the server all who come meanwhile share it: a few hundred. So the 95 and the 99 in a hundred say how long the shop takes, and the 999 in a thousand how well a server goes on beside such work. Were it one in 20,000, the 99 would be about Argon2.
- **A product is put in once in a million requests.** PostgreSQL looks at each new one in every search until it cleans up. Were there two a second, it would work half as long again on each request after ten minutes, and the tables would tell of that.
- **One picture in three is had already,** and is asked for with its `etag`. A picture has 20 to 120 KB.
- **The rows:** 12,000 customers, 2,000 products and the 50,000 orders of a year. All of it fits into the memory of PostgreSQL: a disk would be the same for the three.
- Beside the steady loads 100 customers wait at an order for its state to change, each with a stream of events that stays open, and for each the server asks the database once a second.

## The cases

| Case | First input | Second input | Why it is here |
|---|---|---|---|
| `steady` | The visits at 40% of what the slowest of the three answers in time, and at 70%, with up to 2,000 customers at once; ten minutes each | At 70%, a third of the requests about orders, over HTTP/2 | An ordinary day and a busy one. **How long do most wait, and how long the unlucky ones?** Ten minutes are enough for a collector, a full pool and a file of a log to be seen |
| `ramp` | A quarter more every five seconds until one request in a thousand is late, not served or left out, with up to 2,000 customers at once; then twice that rate, with up to 5,000 | The same, and each cart has thirty products | More come than there is room for. **How much is answered in time at the most, and are some still served when twice as many come, or none?** |
| `sale` | 1,000 customers have the same product in the cart and press at the same moment; there are 100 of it. Ten times, with other customers and another product | Two of ten products in each cart, 100 of each | All of them want the lock of one row. **Exactly 100 must have it; how long until the last one knows?** With two products a program that locks them in the order of the cart stands still in a ring |
| `morning` | Nobody, and within one second 5,000 customers, each with a new connection over TLS, who stay and look around | The same over HTTP/2 | A message to all customers, or the server beside this one has failed. **How long does the first page take, and what does each connection hold of memory?** |
| `start` | From the start of the program to its first right answer from the database, twenty times, the memory it holds then, and the size of the program | The database is there five seconds after the program | Services are started many times a day, and a new copy is started when there are too many customers |
| `payments` | The visits at 40%, while the service that takes payments answers after two seconds | It does not answer in time, and every payment ends in 502 | **Does somebody who looks at a lamp wait because somebody else pays?** A connection to the database that is held during the payment would show here |
| `day` | 24 hours at half of what the slowest answers on as many cores, the three side by side, each with cores, a database and up to 500 customers of its own, the log rotated every hour. Before it and after it each runs alone for ten minutes | None: one run | Memory that grows, a table that is not cleaned, a file that is not closed: none of it shows in ten minutes. **Is the last hour like the first?** |

## How they are asked

- **Each case has a server started for it and a database filled anew.** In `steady` and `payments` ten seconds of the same load come before those that count, and in `ramp` ten seconds of a light one. In `sale`, `morning` and `start`
  nothing comes before: how a server bears what comes all at once is what they ask. Where visits come at a steady rate, the connections of the customers are open before they begin. PostgreSQL does not write to a disk before it answers (`fsync` off), as in the other trials: the disk of the machine is not what
  is compared. In the `day` its cleaning runs (`autovacuum`), and an hour is asked in six parts: k6 keeps every time it took in memory until it ends. The table has the middle one of the six, and the longest of all. After each hour its orders are counted and taken away, as a shop moves old ones elsewhere: with millions of them the last hour would tell of long tables.
- **The server has an eighth of the cores, PostgreSQL two thirds of the others, and k6 with the service that takes payments the rest:** one, four and three of eight, one, seven and four of twelve. PostgreSQL works on a request two to four times as long as the server in Go does. With as many
  cores for each, those of PostgreSQL would be full first, and the tables would tell how fast PostgreSQL is. `ramp` wants twelve: the four of eight are full at 20,000 requests a second, as soon as the one of the server in Go is. `--cores 2,3,3` splits them another way. In `morning` k6 has those of PostgreSQL as well, which has little to do then: a handshake costs k6 more than a server.
- **Over HTTP/1.1 in the first inputs,** as a balancer in front of a service asks it, and over HTTP/2 in two of the second.
- **Every answer is looked at:** its status, the protocol, the first bytes, the number of the thing that was asked for, the total of an order against that of its cart. One wrong answer ends the run.
- **A customer's cookie is made by k6** with the key of the shop, as the shop makes it: most customers signed in on another day.

## What is held after each

- Every new order is one a customer was told of, or one whose customer heard nothing; the total of each is that of its lines.
- The payments the other service took are the orders that are paid, one each.
- Of each product, what is left and what was sold is what there was. After the `sale` nothing is left and nobody bought what was not there.
- PostgreSQL saw no deadlock and had nothing to complain of. Where `start` ends the database before the program is there, a connection that was closed a moment before may still have its
  process, which PostgreSQL cuts and tells of; no program runs then, and that line is not held against a shop.
- The server ends with 0 when it is told to stop, and its log has a line for each request it counted.

## Which number counts

- **From the moment a request is sent to the end of its answer:** the middle one, 95, 99 and 999 in a thousand, and the longest; for all of them, for each route and for each minute, on a page of HTML.
- **k6 takes the times, and `load.py` holds them to the limits when the load is over.** For a limit k6 sorts every time it has every two seconds, and for its own page every ten: after some minutes it would be late itself.
- **A visit begins when it is due.** k6 times a request from when it is sent, not from when it was due, so one that began late would hide that wait. Where k6 left out a visit that was due, or its cores or those of PostgreSQL had less
  than a fifth of their time left, the row is marked and does not count. `load.py --tools` holds k6 to [`oha`](https://github.com/hatoo/oha) at the same page and rate: the two say the same
  when no processor falls asleep between two requests.
- **A limit for each route:** 95 in a hundred within 50 ms and 99 within 100 ms, where a person takes an answer for immediate. Those that work on a password have 250 and 500, the long reports 100 and 250. A table names the routes that passed theirs.
- The processor and the most memory are the server's alone. What PostgreSQL took for an answer has a row of its own.

## Whom it favours

- **The three send the same commands to PostgreSQL,** and it does a good part of the work, so the differences between the languages are smaller here than in the trials of a module.
- **Each language has the library its people take** ([what each is written with](../README.md#what-each-is-written-with)). SG has no router in its library, and the one written by hand here knows its routes: that is less work than a general one does.
- **Argon2 is libsodium's in SG,** and that of a package of the language in Go and in Rust. It is one request in 300,000, and its routes have rows of their own.
- **The keys of a connection are agreed on with X25519 alone.** Go and Rust have X25519MLKEM768 too, which stands a quantum computer and which browsers ask for. SG's library does not have it yet, so k6 does not offer it: they would do more in `morning`.
- **One server and one database on one machine,** with no network between them. A slow network would hide what is compared.
