# shop

A shop: the service people write most, with 50 routes over HTTPS, PostgreSQL behind it, customers who sign in, carts, orders that are kept
whole or not at all, a payment another service is asked for, pictures, reports, a line of the log and the counters for each request. It is
written once in SG, in Go and in Rust, and this page is what the three are held to (choice 4516). It is the trial of
[the whole service](../../benchmarks/README.md): the modules under it were each measured alone, and what a service costs is what they cost
together, with the memory and the log that grow with the hours.

```
shop                                          # serves; its settings come from the environment, below
python3 trials/shop/check.py [--servers sg,go,rust] [--short] [--seed N]
```

Nothing is measured here: `check.py` holds each server to [the model](model.py), a shop in Python, and counts the money and the stock in the
database afterwards. [The load of its customers](load/README.md) comes after it, on servers that are known to answer the same, and then [what they do when something goes wrong](load/trouble.md).

**On this page:** [What each is written with](#what-each-is-written-with) · [The settings](#the-settings) · [Every request](#every-request) ·
[The routes](#the-routes) · [The order and the payment](#the-order-and-the-payment) · [The end](#the-end) · [What is held](#what-is-held)

## What each is written with

| | SG | Go | Rust |
|---|---|---|---|
| HTTP and TLS | `HttpServer`, `TlsServerOptions` | `net/http`, `crypto/tls` | axum on hyper, rustls |
| Which route | by hand: `std` has no router (choice 3838) | `ServeMux` | axum's `Router` |
| PostgreSQL | `DbSource`, the driver of `interpreter/examples/postgres` | pgx, `pgxpool` | tokio-postgres, deadpool |
| The other service | `HttpClient` | `net/http` | reqwest |
| JSON | `IEncodable`, `IDecodable` | `encoding/json/v2` | serde |
| The log | `Log` | `log/slog` | `tracing` |
| Argon2 | libsodium, as [the page of `hash`](../../website/docs/library/hash.md) says | `golang.org/x/crypto/argon2` | the crate `argon2` |

The commands sent to PostgreSQL are the same in the three, one for one, so that the database does the same work for each. The routes, the
fields, the errors and the bytes are the same too; what a person of that language would write otherwise, how the program is cut into files,
how an error is carried, is theirs. So is `HEAD`, which the routers of Go and Rust answer by themselves wherever there is a `GET`, and which
nothing here sends.

## The settings

| Variable | What it is |
|---|---|
| `SHOP_PORT` | The port, at 127.0.0.1 |
| `SHOP_DATABASE` | The address of the database, with no password: `PGPASSWORD` holds that, so that it is on no command line and in no log |
| `SHOP_CONNECTIONS` | How many connections to it at most, 20 |
| `SHOP_FOLDER` | Where the pictures are kept |
| `SHOP_PAYMENTS` | The address of the service that takes payments, `http://127.0.0.1:9000` |
| `SHOP_CERTIFICATE`, `SHOP_KEY` | The files of PEM the server shows |
| `SHOP_SECRET` | The key that signs the cookies, 64 digits of hex |
| `SHOP_LOG` | The file the log goes to; without it, the standard error |
| `SHOP_DRAIN` | How many milliseconds `/ready` says 503 before the server stops taking connections, 0 |
| `SHOP_TRIAL` | `1` in a trial alone: a request with `x-trial: panic` then panics: an order once its rows are written and before they are kept, any other before its work begins |

A setting that is missing or wrong ends the program with 2 and says which; an address of the database that is one of PostgreSQL's and cannot be read
is found by SG's driver only when it connects, so there `/ready` says 503 and the log says why. The server listens before its database answers, and `/ready` says
503 until it does: a service that is started together with its database must not have to be started twice.

## Every request

1. **The route.** A path the shop does not have is 404, and one it has asked with another method 405. A number in a path is 1 to 18 digits
   and not 0; another is 404.
   What a number names and is not there, or not the customer's, is 404 `{"error":"not found"}`.
2. **Who asks.** A route marked C wants a customer and one marked A an administrator: 401 `{"error":"sign in"}` without a cookie that holds,
   403 `{"error":"not allowed"}` for a customer who is no administrator.
3. **The body.** JSON of 64 KB at most, sent as `application/json`: 415 for another type, which also keeps a form of another site from being
   sent in a customer's name, 413 past the limit, 400 `{"error":"not the JSON asked for"}` for what is not JSON or lacks a member or has one of
   another kind. A member that is not known is passed over.
   A request that is refused before its body is read is answered to a client that is still sending it: 256 KB of what is left are read and thrown
   away.
4. **The fields,** of the body or of the query, in the order this page names them: 422 `{"error":"invalid","field":"name"}` for the first that
   is not what it says. A text holds no control character (below U+0020, U+007F to U+009F) and neither U+2028 nor U+2029, so that it is one line
   wherever it is written. A value of a query that is empty is as one that is not given.
5. **The work.** What it asks of the database ends within 5 seconds, the wait for a connection with it, or the answer is 503
   `{"error":"try again"}`, as it is whenever the database refuses or is gone. A panic is 500 and ends that request alone.
   A file that cannot be opened, written or given its name is 500 `{"error":"broken"}`, an answer no cache is to keep, whatever its route says
   of its own, and the log tells why as an error. What was written of the file goes, so no `.part` stays in the folder. An answer that had
   begun when its file failed is cut, so that its client does not take the half for the whole.

Every answer of the program is JSON with no space in it, its members in the order written here, unless the table says otherwise, with
`cache-control: no-store` and `x-content-type-options: nosniff`. An amount is a whole number of cents, as payment services count, and a moment
is a whole second in UTC, `2026-12-28T09:50:25Z`. A page of a list is `page`, from 0, and `size`, 1 to 100, 20 without it.

**The cookie.** `shop` holds `SESSION.CUSTOMER.ROLE.UNTIL.TAG`: 32 random digits of hex, the number of the customer, `customer` or `admin`, the
second of Unix time until which it holds, 30 minutes on, and the HMAC-SHA-256 of all that under `SHOP_SECRET` in the Base64 of URLs with no
`=`. It is `HttpOnly`, `Secure`, `SameSite=Lax`, for the path `/`, kept for 14 days, as long as its session stands. A customer's request is let in by the tag alone, compared
in constant time, with no question to the database, but where a route reads the customer and the account is closed the answer is 401; an administrator's asks it whether the session still stands and is still an
administrator's. After its 30 minutes a cookie is good for `POST /session/renew` alone, which asks the database, so a session that was ended
is dead within half an hour everywhere and at once for an administrator.

**A password** is 10 to 200 bytes and kept as Argon2id with 19 MB, 2 passes and one lane, what OWASP asks for at least, written as
`$argon2id$v=19$m=19456,t=2,p=1$SALT$HASH`. Two are worked on at a time at most, the others wait: each takes 19 MB, and a hundred sign-ins at
once must not take 2 GB. An address that has no account is answered as slowly as one that has, after the same work on a hash of nobody's.

**The log** has one line of JSON for each request once it is answered: `method`, `route` as this page writes it, `status`, `ms`, `customer`, 0 when
nobody signed in, and an id of the request; the `route` of a path or a method the shop does not have is `-`, here and in `/metrics`. A request whose
client went before its answer is 499, and what it asked of the database is ended there too. No address of a person, no mail address, no cookie and
no query goes into it. After `SIGHUP` the file is opened again by its name, which is how a log is rotated. A line the file has no room
for does not stop a request: it is lost, or goes where the library of each program sends it, and the file has its lines again once there is room.

## The routes

`Who` is `{"id":1,"email":"ada@example.com","name":"Ada","role":"customer"}`. An `email` is 3 to 254 bytes with one `@` and something on both
sides of it, no space, and is kept in small letters (`A` to `Z` alone are changed); a `name` is 1 to 100 bytes.

### The session, 5

| Route | | Answer |
|---|---|---|
| `POST /customers` `{email, name, password}` | | 201, `Who`, and a cookie: a session is begun. 409 `{"error":"taken"}` when the address has an account |
| `POST /session` `{email, password}` | | 200, `Who`, and a cookie. 401 `{"error":"wrong address or password"}` for either; after ten in a row within 15 minutes, for an address that has an account or not, 429 `{"error":"wait"}` until 15 minutes have gone by since the last |
| `GET /session` | C | 200, `Who` |
| `POST /session/renew` | | 200, `Who` as the database has it now, and a new cookie of the same session, kept for 14 days more. 401 when its tag is wrong or its session has ended |
| `DELETE /session` | C | 204; the session ends and the cookie is taken away |

### The customer, 6

`Account` is `{"id":1,"email":"ada@example.com","name":"Ada","role":"customer","created":T,"orders":3}`.

| Route | | Answer |
|---|---|---|
| `GET /account` | C | 200, `Account` |
| `PUT /account` `{name}` | C | 200, `Account` |
| `PUT /account/password` `{password, next}` | C | 204; every other session of the customer ends. 403 `{"error":"wrong password"}` |
| `POST /account/close` `{password}` | C | 204; the sessions, the addresses and the cart are deleted, the name and the address of mail are gone, the orders stay, since the books need them, and the cookie is taken away. 403 as above |
| `GET /account/sessions` | C | 200, `{"sessions":[{"created":T,"expires":T,"current":true}]}`, the newest first |
| `GET /account/export` | C | 200, `{"customer":Account,"addresses":[Address],"orders":[Head]}`, both by their numbers, as a file `account.json` |

### The addresses, 4

`Address` is `{"id":1,"name":"Ada","line":"12 Example Street","postcode":"1000","city":"Town","country":"GB"}`: `name` and `city` 1 to 100 bytes,
`line` 1 to 200, `postcode` 1 to 20, `country` two capital letters. One of another customer is 404.

| Route | | Answer |
|---|---|---|
| `GET /addresses` | C | 200, `{"addresses":[Address]}`, by their numbers |
| `POST /addresses` `{name, line, postcode, city, country}` | C | 201, `Address`. 409 `{"error":"too many"}` past 20 |
| `PUT /addresses/{id}`, the same body | C | 200, `Address` |
| `DELETE /addresses/{id}` | C | 204 |

### The products, 8

`Product` is `{"id":1,"sku":"P-1","name":"...","description":"...","category":"tea","price":1990,"active":true,"stock":5}`, and `Line` the same
without `sku`, `description` and `active`. `sku` is 1 to 40 bytes, `name` 1 to 200, `description` 0 to 4,000, `category` 1 to 50, `price` 1 to
100,000,000. One that is not active is 404 to all but `PUT`.

| Route | | Answer |
|---|---|---|
| `GET /products?category=&min=&max=&sort=&page=&size=` | | 200, `{"total":n,"products":[Line]}`: the active ones, of `category` where it is given, priced `min` to `max`, 0 to 100,000,000 each, by `sort`: `id`, `price`, `-price` or `name`, then `id` |
| `GET /products/search?q=` | | 200, `{"products":[Line]}`: the first 20 by `id` whose name or description has every word of `q`, 1 to 100 bytes, in any case; a word is what PostgreSQL's configuration `simple` takes for one, so `by` is not in `bübyz` |
| `GET /products/{id}` | | 200, `Product` |
| `POST /products` `{sku, name, description, category, price, stock}` | A | 201, `Product`. 409 `{"error":"taken"}` when the `sku` is |
| `PUT /products/{id}` `{name, description, category, price, active}` | A | 200, `Product` |
| `DELETE /products/{id}` | A | 204; it is active no longer, since orders name it |
| `PUT /products/{id}/image`, the bytes of a picture, 2 MB at most | A | 200, `{"sha256":"...","type":"image/png","size":n}`. The bytes are read as a stream into a file of their own, which takes its name, the SHA-256, once it is whole. 415 `{"error":"not a picture"}` unless they begin as a PNG, a JPEG or a WebP does |
| `GET /products/{id}/image` | | 200, the bytes read from the file as a stream, with their type and length, `etag` the SHA-256 in quotes and `cache-control: public, max-age=3600`; 304 with no body when `if-none-match` is that `etag` |

### The stock, 3

| Route | | Answer |
|---|---|---|
| `GET /products/{id}/stock` | | 200, `{"product":1,"count":5}` |
| `GET /stock?below=&page=&size=` | A | 200, `{"stock":[{"product":1,"name":"...","count":5}]}`: the active ones with fewer than `below`, 0 to 1,000,000 and 10 without it, the fewest first, then by their numbers |
| `POST /stock/{id}` `{change}` | A | 200, `{"product":1,"count":5}` after `change`, -1,000,000 to 1,000,000 and not 0. 409 `{"error":"too few"}` when it would fall below 0 |

### The cart, 5

| Route | | Answer |
|---|---|---|
| `GET /cart` | C | 200, `{"items":[{"product":1,"name":"...","price":1990,"count":2,"total":3980}],"total":3980}`, by the numbers of the products |
| `POST /cart/items` `{product, count}` | C | 200, `{"product":1,"count":2}`: `count`, 1 to 99, more of it, 99 at most. 422 of `product` when there is no such one |
| `PUT /cart/items/{product}` `{count}` | C | 200, `{"product":1,"count":2}`. 404 when it is not in the cart |
| `DELETE /cart/items/{product}` | C | 204; 404 |
| `DELETE /cart` | C | 204 |

### The orders, 8

`Head` is `{"id":1,"status":"placed","total":3980,"created":T}`. An order of another customer is 404.

| Route | | Answer |
|---|---|---|
| `POST /orders` `{address}`, with `idempotency-key` | C | 201, `Head`: the cart becomes an order, [below](#the-order-and-the-payment). 200 and the first one's `Head` when the key was used before |
| `GET /orders?page=&size=` | C | 200, `{"total":n,"orders":[Head]}`, the newest first |
| `GET /orders/{id}` | C | 200, `{"id":1,"status":"placed","total":3980,"created":T,"address":"Ada, 12 Example Street, 1000 Town, GB","items":[{"product":1,"name":"...","price":1990,"count":2}]}` |
| `POST /orders/{id}/payment` `{card}` | C | 200, `Head`, paid |
| `POST /orders/{id}/cancel` | C | 200, `Head`, cancelled, and what it had taken is back in the stock. 409 `{"error":"too late"}` unless it was `placed` |
| `POST /orders/{id}/shipment` | A | 200, `Head`, shipped, of any customer's order. 409 `{"error":"not paid"}` unless it was `paid` |
| `GET /orders/{id}/events` | C | 200, `text/event-stream`: `event: status` and `data: {"status":"placed"}` at once and at each change, looked for every second, until it is `cancelled` or `shipped`, its client goes or the server stops |
| `GET /orders/{id}/invoice` | C | 200, `text/plain; charset=utf-8`, [below](#the-order-and-the-payment) |

### The reports, 4

Each is an administrator's, and is of the orders `paid` or `shipped` made from the day `from` to the day before `to`, both `2026-12-28`, in UTC.
A field of CSV that holds `,` or `"` stands in quotes, each `"` in it twice; a line ends with `\n`. The two in CSV are `text/csv; charset=utf-8`
and are written as their rows are read: neither is ever held whole.

| Route | | Answer |
|---|---|---|
| `GET /reports/sales.csv?from=&to=` | A | `order,created,customer,product,name,count,price,total` and a line for each product of each order, by order and product |
| `GET /reports/stock.csv` | A | `product,sku,name,count` and a line for each active product, by its number |
| `GET /reports/days?from=&to=` | A | `{"days":[{"day":"2026-12-28","orders":3,"total":3980}]}`, the days that had one |
| `GET /reports/best?from=&to=` | A | `{"products":[{"product":1,"name":"...","count":9,"total":17910}]}`, the 20 that brought in most, then by their numbers |

### The administration, 4

`Customer` is `{"id":1,"email":"ada@example.com","name":"Ada","role":"customer","created":T}`.

| Route | | Answer |
|---|---|---|
| `GET /admin/customers?email=&page=&size=` | A | 200, `{"total":n,"customers":[Customer]}`: those whose address begins with `email`, by their numbers, without those closed |
| `GET /admin/orders?status=&page=&size=` | A | 200, `{"total":n,"orders":[{"id":1,"status":"paid","total":3980,"created":T,"customer":7}]}`, of `status` where it is given, the newest first |
| `PUT /admin/customers/{id}/role` `{role}` | A | 200, `Customer`; their sessions end. 409 `{"error":"yourself"}` for the one who asks |
| `DELETE /admin/customers/{id}/sessions` | A | 204; every session of that customer ends |

### For those who run it, 3

| Route | | Answer |
|---|---|---|
| `GET /health` | | 200, `{"status":"ok"}`, with no question to the database |
| `GET /ready` | | 200, `{"status":"ready"}` when the database answers within a second; 503, `{"status":"not ready"}` when it does not or the server is ending |
| `GET /metrics` | | 200, `text/plain; version=0.0.4`, for Prometheus: `shop_requests_total{route="GET /cart",status="200"}` for each pair there was, and the histogram `shop_request_seconds` with the buckets 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1 and 5 |

## The order and the payment

**An order** is one transaction, and its commands are these, in this order: the address of the customer is read (422 of `address` when it is not
theirs); the order is put in under the customer's `idempotency-key`, and when the key is there already the transaction ends and the first
order is the answer; the lines of the cart are taken out of it and put into the order, each at the price the product has now (409
`{"error":"the cart is empty"}`); the stock of those products is read and locked in the order of their numbers, so that two orders of the same
products never wait for each other in a ring; 409 `{"error":"sold out","product":1}` for the first that has too few or is not active any more, which undoes all of it; the stock
is lowered, the total written, and all is kept. An `idempotency-key` is 1 to 64 of `A-Z a-z 0-9 _ -`, and a request without one is 400
`{"error":"no key"}`, its body not read: a client that heard no answer sends the same again and has one order, not two.

**A payment** must be asked for once however often the customer presses. `{card}` is 1 to 64 of the same characters. The order goes from
`placed` to `paying` and the number of its attempt up by one, in one command, so that of two requests at once one goes on and the other is 409
`{"error":"being paid"}`; an order that is `paid` or `shipped` or `cancelled` is 409 `{"error":"not to be paid"}`. Then, with no connection to the
database held, `POST /charges` of the other service is sent `{"order":1,"amount":3980,"card":"..."}` with `idempotency-key: order-1-1`, the order
and the attempt, and has 3 seconds:

- 200 `{"id":"..."}`: the order is `paid` and keeps the id.
- 402: it is `placed` again and the answer is 402 `{"error":"refused"}`; the next attempt has a new number.
- Anything else, or nothing: whether the card was charged is not known. The order stays `paying`, the answer is 502 `{"error":"no answer from the
  payments"}`, and the next request goes on with the same attempt and the same key, which the other service answers with the charge it made
  or makes it then. An attempt whose server died is taken up the same way after a minute.

**The invoice** is these lines, each amount with two digits after the point:

```
Invoice 1
2026-12-28T09:50:25Z

Ada, 12 Example Street, 1000 Town, GB

2 x Green tea: 39.80
Total: 39.80
```

## The end

At `SIGTERM` `/ready` says 503 at once and for `SHOP_DRAIN` milliseconds all else goes on, which is the time a balancer needs to send the requests
elsewhere. Then the server takes no more connections, ends its streams of events, answers what it has begun within 25 seconds, and ends
with 0. After a request that panicked a program of SG ends with 1, as it does whenever a task panicked; the check takes that 1 only where the
panic it asked for is the only one.

## What is held

Every request of the scenario is sent to the server and to the model, one after another, and the status, the type and the bytes of the answer
are the model's. What the model cannot know it takes from the answer once and holds from then on: the number of a new row, which must be
larger than those before, a moment, which must be now, and the cookie, whose parts are read and whose tag is made again. The status alone is
held where the library of the language answers by itself: a path that is not there, 405, 413, 415 for a type that is not JSON, and 500.

The database counts too (`pg_stat_statements`): where two servers were asked the same requests, it ran each command as often for the one as for
the other. What a pool sends by itself is not counted, and there the three differ: SG's has the session of a connection given again put back as a new one's
before its first command (`reset all` and six more in a transaction, in the trip of that command), and those of Go and Rust give it as
the last request left it.

Before all that each setting is given wrong once, and the program must end with 2 and name it.

Then many ask at once, where the order of things is not known, and the database is asked what came of it: the stock that is left and what was
sold are what there was, every total is that of its lines, no order was made twice for one key, and the payments the other service took are the
orders that are paid, one each. A customer who
leaves while the order waits for a product that is locked has no order, and the database works on it no longer, and one whose upload is refused hears so.
A picture is sent while a folder holds the name it would take and while its folder is a file, and asked for while its file is gone: each is
500 `broken` with `no-store` and no `etag`, the log says so as often, the folder holds what it held, and what is asked next is served.
The log has one line for each request, and `/metrics` counts as many. A stream of events that is open when the
server is told to stop goes on for `SHOP_DRAIN` milliseconds and then ends.
