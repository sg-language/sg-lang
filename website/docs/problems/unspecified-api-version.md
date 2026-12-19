---
title: The request asks for no version of the API
description: The problem of RFC 9457 an application of SG answers when a route of versions of an API takes the path, and the request asks for no version.
---

# The request asks for no version of the API

`https://sg-lang.org/problems/unspecified-api-version` is the `type` of a problem of [RFC
9457](https://www.rfc-editor.org/rfc/rfc9457) that an application built on [SG's HTTP
framework](../library/http.md#httperror) answers, with the status `400 Bad Request`, when a route of the request's path and method serves [versions of an API](../library/http.md#versions-of-an-api), and the request asks for none: not in the segment `{version}` of the route, not in the query `api-version`, nor in a header or a media type the application reads, and the application assumes none (`ApiVersioning.assumed`).

```http
HTTP/1.1 400 Bad Request
content-type: application/problem+json
```

```json
{
  "type": "https://sg-lang.org/problems/unspecified-api-version",
  "title": "The request asks for no version of the API.",
  "status": 400,
  "detail": "The path is served in the versions 1.0 and 2.0: a request asks for one of them.",
  "instance": "/orders",
  "traceId": "4bf92f3577b34da6a3ce929d0e0e4736"
}
```

## The members

| Member | What it is |
|---|---|
| `type` | This page's address |
| `title` | `The request asks for no version of the API.`, unless the application changed it |
| `status` | `400` |
| `detail` | The versions the routes of the path serve, in their order. No text the request sent is written back |
| `instance` | The path of the request, without its query |
| `traceId` | The trace of the request, W3C's: the one the client sent in `traceparent`, or one the server made. The application's log names the request by it |

An application may add members of its own after these. A client asks for one of the versions the `detail` names, in the query (`/orders?api-version=2.0`) or where the API's documents say.
