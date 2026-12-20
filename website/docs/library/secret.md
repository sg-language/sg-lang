---
title: Secrets
description: Secret, a text the program keeps hidden, written as *** wherever it is written and its bytes written over with zeros where it ends.
sidebar_position: 7.5
---

# Secrets

`Secret` is at the top of `std`, named with nothing written before it.

## `Secret`

A text the program keeps hidden: a password, a key of an API, an address of a database with its password in it.
It is read from a text, as the settings a program decodes read one, and is written as `***` wherever it is
written, in a text, in the log, in JSON. Its bytes lie in one place, which it takes with it when it moves, and are written
over with zeros where it ends. It is neither copied nor compared: a copy would be a second place its bytes lie
in, and `==` would take a time that tells where two of them differ. A text it was made from is the program's
own, and stays where it was.

| Signature | What it does |
|---|---|
| `Secret Secret(read string text)` | A secret of a copy of `text` |
| `read string reveal(read this)` | The text, lent to the call that needs it, with no copy |
| `bool isEmpty(read this)` | Whether it holds no text |

```sg
struct Database : IDecodable, IEncodable {
    string host
    Secret password
}

void main() {
    match Json.decode<Database>("{\"host\": \"db.local\", \"password\": \"hunter2\"}") {
        Ok(db) => {
            print($"{db.password}")
            print(Json.encode(db) ?? "")
            print(db.password.reveal().length())
        }
        Error(e) => print(e)
    }
}
```

```text
***
{"host":"db.local","password":"***"}
7
```
