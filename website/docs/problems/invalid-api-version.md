---
title: The version of the API the request asks for is not one
description: The problem of RFC 9457 an application of SG answers when a request asks for a version of an API that is not written as a version.
---

# The version of the API the request asks for is not one

`https://sg-lang.org/problems/invalid-api-version` is the `type` of a problem of [RFC
9457](https://www.rfc-editor.org/rfc/rfc9457) that an application built on [SG's HTTP
framework](../library/http.md#httperror) answers, with the status `400 Bad Request`, when a route of the request's path and method serves [versions of an API](../library/http.md#versions-of-an-api), and what the request asks for is not a version: a version is a major and a minor, `1.0`, a major alone, `1`, a date, `2026-12-16`, alone or before numbers, `2026-12-16.1.0`, and a status of letters and digits after them, `1.0-beta`. When the application reads a version from the path alone, such a request is answered `404`, as a path no route has.

```http
HTTP/1.1 400 Bad Request
content-type: application/problem+json
```

```json
{
  "type": "https://sg-lang.org/problems/invalid-api-version",
  "title": "The version of the API the request asks for is not one.",
  "status": 400,
  "detail": "A version is written `1`, `1.0`, `2026-12-16` or `1.0-beta`, and the path is served in the versions 1.0 and 2.0.",
  "instance": "/orders",
  "traceId": "4bf92f3577b34da6a3ce929d0e0e4736"
}
```

## The members

| Member | What it is |
|---|---|
| `type` | This page's address |
| `title` | `The version of the API the request asks for is not one.`, unless the application changed it |
| `status` | `400` |
| `detail` | The versions the routes of the path serve, in their order. No text the request sent is written back |
| `instance` | The path of the request, without its query |
| `traceId` | The trace of the request, W3C's: the one the client sent in `traceparent`, or one the server made. The application's log names the request by it |

An application may add members of its own after these. A client writes the version as the `detail` says.
