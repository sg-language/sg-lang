---
title: A program of many endpoints
description: A program of HTTP past one file, kept by feature: each feature a folder with its state and its endpoints, and a public function that adds its routes to a group the program hands it; the links a feature gives its group, the names of its endpoints and the links made to them, what its routes say of themselves, and the routes of the inner network.
sidebar_position: 20.5
guide: true
---

# A program of many endpoints

A small server is one file: an [`HttpApp`](./http.md#httpapp), its state and a route for each endpoint. As it
grows, its endpoints are kept by feature, the products, the orders, the accounts, and in SG [a folder is a
module](../learn/book/09-modules.md), so a feature is a folder. It holds the state of the feature, its endpoints,
and a public function that adds its routes to a [group](./http.md#groups-of-routes) it is handed. What ASP.NET
Core keeps in a controller is kept in a folder, and the program is the folder that holds them: its `main.sg` makes
the state, and says where the routes of each feature go.

This page builds a shop of two features:

```text
shop/
  main.sg          the state of the program, its links, and where each feature's routes go
  client.sg        a client in the same program, so that the example ends
  products/
    catalog.sg     the state of the feature: what the shop sells
    routes.sg      its routes and its endpoints
  orders/
    book.sg        the state of the feature: the orders taken
    routes.sg      its routes, its link, its endpoints and a link made to one
```

## The program

`main.sg` holds the state of the whole program, and gives each feature the part of it the feature needs:

```sg title="shop/main.sg"
use orders
use products

// The state of the program: each feature is given the part of it that it needs.
struct Shop {
    shared Catalog catalog
    shared OrderBook orders
}

// A link of every request, which writes what the routes found for it.
struct Logged : IMiddleware {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        var endpoint = read ctx.endpoint
        if endpoint is null {
            print($"  {ctx.request.path()}: no endpoint".toString())
        } else {
            var said = $"  {endpoint.method} {endpoint.template}, {endpoint.name}".toString()
            var limit = endpoint.route.maxBodyBytes
            if limit is not null {
                said = $"{said}, a body of at most {limit} bytes".toString()
            }
            print(said)
        }
        return await next.runAsync(ref ctx)
    }
}

async Result<HttpApp<Shop>, AppError> start(ref AppHost host) {
    var shop = new shared Shop { catalog = new shared Catalog(), orders = new shared OrderBook() }
    var app = HttpApp(host, share shop)
    app.server.stopOnSignals = false
    app.listenUnix("shop.sock")
    app.listenUnix("admin.sock", ListenOptions { name = "admin" })
    app.use(new Logged {})
    var catalog = app.routes.group("/api/products", share shop.catalog)
    products.addRoutes(ref catalog)
    var book = app.routes.group("/api/orders", share shop.orders, Route { maxBodyBytes = 16_000 })
    orders.addRoutes(ref book)
    var admin = app.routes.listener("admin", share shop.orders)
    orders.addAdminRoutes(ref admin)
    return Ok(app)
}

async Result<void, AppError> main(List<string> args) {
    var stop = CancellationSource()
    var token = stop.token()
    var client = ask(stop)
    try await HttpApp.runAsync(start, "SHOP", args, token)
    _ = await client
    return Ok()
}
```

`app.routes.group("/api/products", share shop.catalog)` makes a group of the prefix `/api/products` whose
endpoints are given `shop.catalog`, a `Catalog`, and nothing else of the shop. The group is kept in a variable and
lent `ref` to the feature, which adds its routes to it; while it is used, the routes it was lent from wait, and the
next group is made once the feature has returned. Both features have an `addRoutes`, so `main.sg` writes each with
its module in front, `products.addRoutes`: with both `use` lines, a bare `addRoutes` is an error that says so.

The shop listens on two Unix sockets here, so that the example needs no port: one for every client, as
`app.listen("0.0.0.0:443")` would be, and one for the inner network, named `admin` (see [below](#the-routes-of-the-inner-network)).

## A feature

```sg title="shop/products/catalog.sg"
// The state of the feature: what the shop sells, read by every request and changed by none.
public struct Catalog {
    List<Product> products

    public Catalog create() {
        return Catalog {
            products = List<Product> {
                Product { id = 1, name = "pen", price = 150 },
                Product { id = 2, name = "ink", price = 400 }
            }
        }
    }
}

struct Product : IEncodable, IClonable {
    long id
    string name
    long price
}
```

```sg title="shop/products/routes.sg"
// The routes of the feature, added to the group the program hands it.
public void addRoutes(ref RouteGroup<Catalog> group) {
    group.get("", listProducts)
    group.get("/{id}", getProduct)
}

struct ProductKey : IDecodable {
    long id
}

Result<JsonAnswer<List<Product>>, HttpError> listProducts(NoArgs args, read Catalog catalog, ref HttpContext ctx) {
    return Ok(JsonAnswer { value = catalog.products.clone() })
}

Result<JsonAnswer<Product>, HttpError> getProduct(ProductKey key, read Catalog catalog, ref HttpContext ctx) {
    for product in read catalog.products {
        if product.id == key.id {
            return Ok(JsonAnswer { value = product.clone() })
        }
    }
    return Error(HttpError.status(404))
}
```

The feature shows the program two names: its state, `Catalog`, which the program makes and keeps, and
`addRoutes`, which takes a group of that state. Its endpoints and the structs they read are not public: the
program reaches them through their routes alone, and the feature changes them as it likes. An endpoint is given
the state of its group, `read Catalog catalog`, so a feature knows nothing of the shop, and the other features
know nothing of it. Its templates are written from the prefix it is handed: `""` is `/api/products` itself, and
`/{id}` a product, so the program can move the feature without changing it.

## A feature with a link of its own

```sg title="shop/orders/book.sg"
// The state of the feature: the orders taken, which requests add to.
public struct OrderBook {
    atomic long last
    shared locked List<Order> orders

    public OrderBook create() {
        return OrderBook { last = atomic 0, orders = new shared locked List<Order>() }
    }
}

struct Order : IEncodable, IClonable {
    long id
    string customer
    long product
    int count
}
```

```sg title="shop/orders/routes.sg"
// The routes of the feature: those of every client, and those of the inner network, each added to the
// group the program hands it for them.
public void addRoutes(ref RouteGroup<OrderBook> group) {
    group.use(new NotKept {})
    group.post("", placeOrder)
    group.get("/{id}", getOrder)
}

public void addAdminRoutes(ref RouteGroup<OrderBook> group) {
    group.get("/orders", countOrders)
}

struct OrderKey : IDecodable, IEncodable {
    long id
}

struct NewOrder : IDecodable, IValidatable {
    string customer
    long product
    int count = 1

    public void validate(read this, ref Checks check) {
        check.range("count", this.count, 1, 100)
    }
}

struct Count : IEncodable {
    long orders
}

// A link of the group: an order is its customer's, so no cache on the way keeps it.
struct NotKept : IMiddleware {
    public async Result<void, HttpError> invokeAsync(read this, ref HttpContext ctx, read Next next) {
        _ = ctx.response.headers.set("cache-control", "no-store")
        return await next.runAsync(ref ctx)
    }
}

Result<Created<Order>, HttpError> placeOrder(NoArgs args, NewOrder asked, read OrderBook book, ref HttpContext ctx) {
    var id = book.last.fetchAdd(1) + 1
    var order = Order { id = id, customer = asked.customer.clone(), product = asked.product, count = asked.count }
    lock book.orders as orders {
        orders.add(order.clone())
    }
    return Ok(Created { location = ctx.links.path(getOrder, OrderKey { id = id }), value = order })
}

Result<JsonAnswer<Order>, HttpError> getOrder(OrderKey key, read OrderBook book, ref HttpContext ctx) {
    lock book.orders as orders {
        for order in read orders {
            if order.id == key.id {
                return Ok(JsonAnswer { value = order.clone() })
            }
        }
    }
    return Error(HttpError.status(404))
}

Result<JsonAnswer<Count>, HttpError> countOrders(NoArgs args, read OrderBook book, ref HttpContext ctx) {
    return Ok(JsonAnswer { value = Count { orders = book.last.load() } })
}
```

The orders change their state, so what they keep between requests is `atomic` or `locked`: several requests are
served at once, and each endpoint is given the state `read`. `addRoutes` gives its group a link, `NotKept`, which runs for
the routes of the group alone: after the links of the application, `Logged` here, and before the endpoint, as
[the order of the links](./http.md#the-order-of-the-links) says. The answers of the products, of another group,
are not marked. A feature can give its routes to more than one group: `addAdminRoutes` adds those of the inner
network to the one the program hands it for them.

## Names and links

Each endpoint has a name, with nothing written: its module from the root of the program and its function,
`orders.placeOrder`. `Logged`, a link of the whole application, reads it in `ctx.endpoint` once the route is found,
with the method and the template with the prefix of its group: what the log of requests writes, and what tells
the endpoints apart. Two features may each have a `getOrder`, and their names are not one. A function given to two
routes would give both one name, so the start refuses it unless [`Route { name = "..." }`](./http.md#route) gives
one of them a name of its own.

`placeOrder` answers `201 Created` with the place of the new order, a link made from the endpoint that gives it:
`ctx.links.path(getOrder, OrderKey { id = id })` is `/api/orders/1`. The link is made from the route as the program
added it, the prefix of the group in front, so the feature writes no path of its own, and a group moved elsewhere
moves its links with it. `getOrder` reads an `OrderKey`, so the link is made of one: a struct of another type is an
error of the compiler, and the link [reads back](./http.md#links-made-from-a-route) as the same struct.

## What a route says of itself

Each route can say what the links before its endpoint need to know of it, with a [`Route`](./http.md#route) given
after the endpoint. A group given one, after its state, gives it to each of its routes: `/api/orders` is given
`Route { maxBodyBytes = 16_000 }`, the most bytes of the body of a request for its routes in place of the server's
limit, and a route's own is over its group's. `Logged` reads it in `ctx.endpoint` too. A request no route takes,
as `/orders` through the socket of every client, finds no endpoint.

## The routes of the inner network

`app.routes.listener("admin", share shop.orders)` makes a group whose routes only a request through the listener
named `admin` finds: here a Unix socket, which only the programs of the machine reach; on a server, a port of the
inner network as well. A request through another listener finds them no more than a path no route has: `GET
/orders` through `shop.sock` is answered 404, which says nothing of a route being there. The feature that owns the
orders gives these routes too, so what it keeps stays in its folder.

## It runs

```sg title="shop/client.sg"
// A client in the same program, so that the example ends: it asks through the socket of every client, and
// through that of the inner network, and writes the status of each answer, a `cache-control` and a `location`
// it has, and the body of one that went well.
async Result<void, IoError> ask(CancellationSource stop) {
    var asked = List<string> {
        "shop.sock", "GET /api/products",
        "shop.sock", "GET /api/products/2",
        "shop.sock", "POST /api/orders",
        "shop.sock", "GET /api/orders/1",
        "shop.sock", "GET /orders",
        "admin.sock", "GET /orders"
    }
    var i = 0
    while i < asked.length() {
        var conn = try await connect(asked[i])
        var request = asked[i + 1]
        var body = ""
        if request.startsWith("POST") {
            body = "{\"customer\":\"ada\",\"product\":2,\"count\":3}"
        }
        try await conn.writeBytesAsync($"{request} HTTP/1.1\r\nhost: here\r\naccept: application/json\r\ncontent-type: application/json\r\ncontent-length: {body.length()}\r\nconnection: close\r\n\r\n{body}".toString().asBytes())
        var got = List<byte>()
        var buffer = byte[4096](0)
        while true {
            var n = try await conn.readBytesAsync(ref buffer[..])
            if n == 0 {
                break
            }
            got.addAll(buffer[0..n])
        }
        var text = string.fromUtf8(got[..]) ?? ""
        var head = text.before("\r\n\r\n") ?? ""
        var said = $"{request} through {asked[i]}: {head.before("\r\n") ?? head}".toString()
        for line in head.split("\r\n") {
            if line.startsWith("cache-control: ") || line.startsWith("location: ") {
                said = $"{said} ({line})".toString()
            }
        }
        if head.startsWith("HTTP/1.1 2") {
            said = $"{said}, {text.after("\r\n\r\n") ?? ""}".toString()
        }
        print(said)
        i += 2
    }
    stop.cancel()
    return Ok()
}

// The connection, once the server listens.
async Result<UnixStream, IoError> connect(read string path) {
    for _ in 0..500 {
        var tried = await UnixStream.connectAsync(path)
        if tried is Ok(_) {
            return tried
        }
        await Task.delay(10)
    }
    return Error(IoError.ConnectionRefused)
}
```

`sg shop` runs the folder as the program, and `sg build shop` makes one executable of it. It prints, with the
log's lines on the standard error:

```text
  GET /api/products, products.listProducts
GET /api/products through shop.sock: HTTP/1.1 200 OK, [{"id":1,"name":"pen","price":150},{"id":2,"name":"ink","price":400}]
  GET /api/products/{id}, products.getProduct
GET /api/products/2 through shop.sock: HTTP/1.1 200 OK, {"id":2,"name":"ink","price":400}
  POST /api/orders, orders.placeOrder, a body of at most 16000 bytes
POST /api/orders through shop.sock: HTTP/1.1 201 Created (cache-control: no-store) (location: /api/orders/1), {"id":1,"customer":"ada","product":2,"count":3}
  GET /api/orders/{id}, orders.getOrder, a body of at most 16000 bytes
GET /api/orders/1 through shop.sock: HTTP/1.1 200 OK (cache-control: no-store), {"id":1,"customer":"ada","product":2,"count":3}
  /orders: no endpoint
GET /orders through shop.sock: HTTP/1.1 404 Not Found
  GET /orders, orders.countOrders
GET /orders through admin.sock: HTTP/1.1 200 OK, {"orders":1}
```

## A package of routes

A [package](../learn/book/09-modules.md#packages) gives its routes the same way: its public state type and an
`addRoutes` that takes a group of it. The program names the package in `sg.project`, keeps its state in a field of
its own, as `shared Catalog catalog` is kept here, and hands it a group: `var group =
app.routes.group("/api/reviews", share shop.reviews)`, then `reviews.addRoutes(ref group)`. The package sees its
own state and the group it is handed, and nothing of the program; the program sees only what the package makes
public.
