# The gateway

A program that stands before two servers of HTTP and passes on what it is asked: a reverse proxy, in SG, Go and Rust (choice 4634). [`web_programs.py`](../../web_programs.py) starts it, asks it and makes the tables. How anything here is measured is in
[How it is measured](../../../benchmarks/method.md).

**Nothing here has been measured yet.** The cases and both of their inputs were chosen before a number was seen, and the second inputs are not run while SG is mended (choice 4057).

| Folder | What it stands on |
|---|---|
| [`sg`](sg/gateway.sg) | `HttpServer` and `HttpClient` of `std.http` |
| [`go`](go/gateway.go) | `httputil.ReverseProxy` of Go's library, with a `RoundTripper` of ours that chooses the server |
| [`rust`](rust/src/main.rs) | [hyper](https://hyper.rs), its server as in hyper's `examples/gateway.rs`, its client the one of `hyper-util` that keeps connections, as in axum's `examples/reverse-proxy` |

`gateway PORT [--http2] BACKEND BACKEND...` starts each of them. With `--http2` it speaks HTTP/2 to those who ask it; to the servers behind it speaks HTTP/1.1 either way.

## What each does

- The servers behind are asked in turn, over connections that are kept.
- **The headers** go on as they came, but for those meant for one connection alone (RFC 9110, 7.6.1), those the `Connection` header names among them. `X-Forwarded-For`, `X-Forwarded-Host` and `X-Forwarded-Proto` are written anew, since what a client says of itself there is not to be believed. The answer has `Via: 1.1 gateway`.
- **Bodies are passed on as they come, both ways**, and never held whole.
- An answer or a body that is cut is passed on as a cut one, so that nobody takes the half for the whole.
- **A server that does not answer is left alone for a second**, and a request without a body is asked of the other. One with a body is answered 502, since what was read of the body is gone; so is every request when both are gone.

## The cases

| Case | What is asked | Why it is here | Input |
|---|---|---|---|
| `gateway-small` | As much as the gateway answers | It is a server and a client in one program, and each request is one of both: what a gateway costs is what the two cost together. The most common piece of a system of services | 1 KB back, 50 clients |
| `gateway-rate` | Requests at a steady rate, each answer timed from when its request was due | A gateway answers nothing itself, so **the time it adds** is what its users see of it | 40% of what the slowest of the three answers, 100 clients |
| `gateway-upload` | Bodies sent through it | Pictures, backups. The memory tells whether a body is held whole | 1 MB, 8 clients. Behind stands [`peer.c`](../../peer.c), which reads the body and tells what it held |
| `gateway-falls` | HTTP/2 before it, large answers, and one of the two servers is killed halfway | The second input of the three. **Servers do fall**, and a gateway is there for that day. Eighty answers are on their way at any time, and those of the server that falls are lost whatever the gateway does; how many more are is what is counted | 1 MB back, 8 clients with 10 requests at once |

## How it is asked

As [`web`](../web/README.md#how-they-are-asked) is, by `h2load`, `oha` and [`asks.c`](../load/asks.c), with a difference: the two servers behind need processors too. **The gateway has a quarter of them, the servers behind it a half and what asks it a quarter**, so that it is the gateway that falls behind first.
Those behind are nginx 1.30.9, two workers of it each, built from its source by [`peers.py`](../../peers.py). Their time is not in the numbers.

**How each is held to it.** `--check` puts two servers of our own behind the gateway that tell what they were asked, and holds it to all that is said above: the path as it was written, a header that comes twice, the headers for one connection, bodies of up to 3 MB with a length and in chunks, statuses without a body, a redirect and a compressed answer passed on as they are,
answers and bodies that are cut, connections that are kept, and one server, then both, that fall and come back. The same over HTTP/2 for what is written differently there.

## Whom it favours, and what to know

- **Go's library has the whole of it but the choice of the server.** It is 130 lines there, 180 in Rust and 280 in SG, where the rules for the headers and for the bodies are the program's own.
- **SG copies a body once more on its way in.** `ctx.request.bodyReader()` lends the body to the application, and `HttpClient` takes one it owns, so the pieces go through a channel. It counts in `gateway-upload`, against SG.
- **SG asks before it sends a body of 1 MB** (`Expect: 100-continue`), as its client does for every large body: one more way there and back. Go's and Rust's clients send at once. Against SG.
- **SG reads the address of each request anew** (`Url.parse`), where the other two change the host in the address they have. Against SG.
- Go keeps two idle connections to a server unless it is told otherwise, and is told 1,000 here; it is given a pool of buffers, as its documentation advises for a proxy with much to do. In Go's favour.
- Rust's runtime is the one of `#[tokio::main]`, with a thread for each processor, since the connections it keeps are shared between them. The profile is that of the other programs on hyper.
- SG passes an answer on with `writeFromAsync`, through a block as large as the answer, 64 KB at the most; Go takes one of 64 KB from its pool, and Rust passes on what its library read.
- SG has its limits of time on, as `HttpOptions` has them; the other two have none.

**Left out:** TLS, whose cost [`web`](../web/README.md) and [`std/crypto`](../../std/crypto.md) measure; WebSocket and other upgrades, which `std` has not; asking a server now and then whether it is well; and a body sent a second time.
