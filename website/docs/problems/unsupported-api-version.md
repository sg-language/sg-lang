---
title: The path is not served in the version of the API the request asks for
description: The problem of RFC 9457 an application of SG answers when a request asks for a version of an API that no route of its path serves.
---

# The path is not served in the version of the API the request asks for

`https://sg-lang.org/problems/unsupported-api-version` is the `type` of a problem of [RFC
9457](https://www.rfc-editor.org/rfc/rfc9457) that an application built on [SG's HTTP
framework](../library/http.md#httperror) answers, with the status `400 Bad Request`, when a route of the request's path and method serves [versions of an API](../library/http.md#versions-of-an-api), and none of them is the one the request asks for. When only the path of the request says the version, in the segment `{version}` of the route, the request is answered `404` instead, as a path no route has.

```http
HTTP/1.1 400 Bad Request
content-type: application/problem+json
```

```json
{
  "type": "https://sg-lang.org/problems/unsupported-api-version",
  "title": "The path is not served in the version of the API the request asks for.",
  "status": 400,
  "detail": "The path is served in the versions 1.0 and 2.0.",
  "instance": "/orders",
  "traceId": "4bf92f3577b34da6a3ce929d0e0e4736"
}
```

## The members

| Member | What it is |
|---|---|
| `type` | This page's address |
| `title` | `The path is not served in the version of the API the request asks for.`, unless the application changed it |
| `status` | `400` |
| `detail` | The versions the routes of the path serve, in their order. No text the request sent is written back |
| `instance` | The path of the request, without its query |
| `traceId` | The trace of the request, W3C's: the one the client sent in `traceparent`, or one the server made. The application's log names the request by it |

An application may add members of its own after these. A client asks for one of the versions the `detail` names.
