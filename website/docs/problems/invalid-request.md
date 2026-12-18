---
title: The request has values that are not taken
description: The problem of RFC 9457 an application of SG answers when what a request sent reads, and its values are not taken.
---

# The request has values that are not taken

`https://sg-lang.org/problems/invalid-request` is the `type` of a problem of [RFC
9457](https://www.rfc-editor.org/rfc/rfc9457) that an application built on [SG's HTTP
framework](../library/http.md#httperror) answers when what a request sent reads, and one value of it or more is
not taken: a text where a number is read, a member that is missing, or a check of the application that fails. Of
the body, JSON or a form, the status is `422 Unprocessable Content`; a body that is not JSON at all is answered
`400` with the type `about:blank` instead. Of the route or the query, which an [endpoint of a
function](../library/http.md#endpoints-of-a-function) reads into a struct, the status is `400 Bad Request`.

```http
HTTP/1.1 422 Unprocessable Content
content-type: application/problem+json
```

```json
{
  "type": "https://sg-lang.org/problems/invalid-request",
  "title": "The request has values that are not taken.",
  "status": 422,
  "detail": "The body does not read as the type the endpoint asks for.",
  "instance": "/orders",
  "traceId": "4bf92f3577b34da6a3ce929d0e0e4736",
  "errors": [
    { "pointer": "#/lines/1/price", "code": "wrongKind", "detail": "must be a number" },
    { "pointer": "#/e-mail", "code": "email", "detail": "is not an address" }
  ]
}
```

```json
{
  "type": "https://sg-lang.org/problems/invalid-request",
  "title": "The request has values that are not taken.",
  "status": 400,
  "detail": "The route or the query does not read as the type the endpoint asks for.",
  "instance": "/orders/seven",
  "traceId": "4bf92f3577b34da6a3ce929d0e0e4736",
  "errors": [
    { "parameter": "id", "code": "wrongKind", "detail": "must be a whole number" },
    { "parameter": "page", "code": "twice", "detail": "is given twice" }
  ]
}
```

## The members

| Member | What it is |
|---|---|
| `type` | This page's address |
| `title` | `The request has values that are not taken.`, unless the application changed it |
| `status` | `422` for the body, `400` for the route or the query |
| `detail` | What was read: `The body does not read as the type the endpoint asks for.` for JSON, `The form does not read as the type the endpoint asks for.`, or `The route or the query does not read as the type the endpoint asks for.` |
| `instance` | The path of the request, without its query |
| `traceId` | The trace of the request, W3C's: the one the client sent in `traceparent`, or one the server made. The application's log names the request by it |
| `errors` | Each value that is not taken, in the order of the body of JSON, or of the fields of the struct a form, the route or the query is read into, at most 100 |

An application may add members of its own after these.

## An item of `errors`

| Member | What it is |
|---|---|
| `pointer` | Where the value is in the body, a JSON Pointer ([RFC 6901](https://www.rfc-editor.org/rfc/rfc6901)) written as the fragment of an address, in the names the client sent: `#/lines/1/price` is the member `price` of the second item of `lines`. A member that is missing, and a check of an object, are placed at the member they name. Of a form, the field the values of a name go into, as the struct writes it: `#/count` |
| `parameter` | Of the route or the query, in place of `pointer`: the name of the value, as the struct it is read into writes it: `id` |
| `code` | What is wrong, a word a client can match: one of the codes below |
| `detail` | What is wrong, in English, for a person |

No value the request sent is written back in an item.

## The codes

| Code | What is wrong |
|---|---|
| `missing` | A member that must be there is not |
| `null` | A `null` where a value must be |
| `wrongKind` | A value of another kind: a text where a number is read |
| `outOfRange` | A number that does not fit, or a fraction where a whole number is read |
| `wrongLength` | A list of another length than the one taken |
| `twice` | A member, or an item of a set, given twice; of the query, a name given twice for a value that is not a list |
| `unknownMember` | A member that is not taken |
| `unknownVariant` | A name of a variant that is not one |
| `invalidText` | A text that does not read as what it stands for: a time, a length of time, an address |
| `tooManyErrors` | More errors than are written: the reading stopped |
| `length` | A text that is shorter or longer than the application takes, counted in characters |
| `range` | A value below or above what the application takes |

Any other code is the application's own, from a check it wrote: `email` above. A client that does not know a code
reads its `detail`.
