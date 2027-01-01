# A template, a text kept apart from its values

*A page of [the foundation](README.md) that five of its parts ask for. A template was decided as one feature of the
language before any of them started ([choice
3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)), and what `HtmlText` does with it
was decided with the last measurement ([choice
3143](../../decisions/2026-12-08.md#the-last-measurement-and-html-from-a-template)). Written on 8 December 2026.
Its first slice, made at once, was gone over together when the client of HTTP started, and is built ([choices 3392
and 3396 to 3404](../../decisions/2026-12-12.md#a-template-made-at-once)); proposals 1 to 6, 10 and 12 are decided,
each marked where it stands. Its second slice, a template lent (proposals 7 to 9), was gone over as it was built,
before the log, whose `LogText` takes it ([choices 3973 and 3974](../../decisions/2026-12-21.md#the-door-of-the-log)),
and is built ([choices 3988 to 3993](../../decisions/2026-12-21.md#a-template-lent)); the types of the other parts
are gone over with the slice that takes them.*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [The calls](#the-calls) · [The values](#the-values) ·
[A template lent to a function](#a-template-lent-to-a-function) ·
[A mistake in a template](#a-mistake-in-a-template) · [The five of `std`](#the-five-of-std) ·
[`HtmlText`](#htmltext) · [Not taken](#not-taken) · [What grows without breaking](#what-grows-without-breaking) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

Five parts of the foundation take a `$"..."` and must not make a plain text of it:

| Type | Part | What it does with the template and the values |
|---|---|---|
| `Message` | [9, messages](localization.md#a-message) | The template is the key of a translation; each value goes where the translation puts it, written as the reader writes it |
| `SqlText` | [10, a database](sql.md#commands) | The template is the text of the command; each value is a parameter, never a part of the text |
| `Url` | [14, the client](http-client.md#addresses) | Each value is encoded for its place, so it cannot add a segment, a parameter or a fragment, or change the host |
| `LogText` | [17, the log](observability.md#the-log) | The template names the line; each value is a field, with the text it was written by as its name; a line that is off formats nothing |
| `HtmlText` | [18, the measurement](benchmarks.md#the-cases) | Each value is escaped for its place in the page, and refused where no escaping makes it safe |

Each is the same thing: a text the program wrote, known when it is compiled, kept apart from the values found while
it runs, and given to a type that decides what each value becomes. Made into a `string` first, the values are part
of the text before the type sees them, and a value that holds a quote, a `/` or a `<` changes what the text says:
the oldest flaw of programs on the web, in SQL, in addresses and in pages.

The aim: one feature for the five and for a package's own (a command of the shell, a query of GraphQL), that costs
what the calls written by hand cost, allocates nothing of its own, checks the type of each value where it is
written, and gives a text made while the program runs no way in.

## Where SG stands

- **`$"..."` is a feature of the language** ([text formatting](../../rules/text.md#text-formatting)), checked when
  the program is compiled, and it allocates nothing. Its value borrows its arguments and has `IFormattable`, so
  `print`, `writeLine` and `text.write` write it straight into their block; where a `string` is asked for it is an
  error, with the hint `.toString()`. A width and a letter may follow a value (`{price,8:F2}`), checked against its
  type ([the letters](../../rules/text.md#the-letters)), and `$"""` holds quotes and lines ([raw
  text](../../rules/text.md#raw-text)).
- **Kept in a variable,** `var line = $"hi {name}"` lends each place written in it until the last use of `line`
  (choice 2110); a value with no name, other than a literal or a const, cannot be kept.
- **A line of `Log` is made only when its level is on** ([the log](../../rules/library.md#log)): it is a
  `LogText`, a template lent, and a level that is off returns before `into`, so a call in it does not run. A
  program's own text made only when it is needed is a `Template<R>` too, or a `read Func<string>` given a lambda
  (3064).
- **A struct that names `IFromTemplate` takes a `$"..."` apart** ([the rules of
  types](../../rules/types.md#a-type-made-from-a-template)): given where the struct is asked for, the template is
  made into it at once, by calls of the struct (slice 1); given where a `Template<R>` is asked for, it is lent to
  the function, which makes it when it asks (slice 2, [a template lent](../../rules/types.md#a-template-lent)).
  `Message`, `SqlText`, `Url`, `LogText` and `HtmlText` are decided, and none is built.
- **No code of a program runs in the compiler.** A const calls no function ([no call in a
  const](../../rules/types.md#no-call-in-a-const), choice 1606): a const given the value of a call was built in the
  hundred-and-fourth slice and taken out in the hundred-and-forty-fifth ([deferred](../../deferred.md)). There are
  no macros, and no overloads: a type has one method of a name ([choice
  2908](../../decisions/2026-12-05.md#an-interface-of-the-programs-own)).
- **A record of a type** that the compiler writes, and by which two types are told apart, was decided for the
  items of a request ([choice 3094](../../decisions/2026-12-08.md#the-state-of-a-program-and-commands-on-the-pool))
  and is built under `Items` ([choice 3724](../../decisions/2026-12-17.md#items)), which is the one way a program
  reaches it; it is not reflection.

## How others do it

| | A text with values, given to a type | What was taken back |
|---|---|---|
| C# | Since C# 10, a `$"..."` given to a type marked `[InterpolatedStringHandler]` becomes calls of it: a constructor told the length of the text and the count of the values, which may say no (`out bool shouldAppend`, and then no value is even evaluated), `AppendLiteral` for each piece, and `AppendFormatted<T>(value, alignment, format)` for each value, by its type, without a box. An attribute gives the constructor other arguments of the call, such as the logger (`[InterpolatedStringHandlerArgument]`) | C# 6 gave `FormattableString`, its values boxed in an `object[]`. EF Core 3.0 split `FromSql` into `FromSqlRaw` and `FromSqlInterpolated`: a text and a template under one name sent a command with its values in its text whenever a `$"..."` became a `string` first, and EF Core 7 brought `FromSql` back for the template alone. The log of .NET keeps a second notation, `"Order {OrderId}"` with arguments, and its analyzer warns against a `$"..."` there (CA2254), which loses the template |
| Swift | A type that has `ExpressibleByStringInterpolation` names a builder, and the compiler calls `appendLiteral` and `appendInterpolation`, which a type overloads by the type of a value and by labels (`\(price, format: .currency(code: "EUR"))`). `LocalizedStringKey` makes its key of the template, `Hello, %@`; `Logger` takes the privacy of each value in its place, `\(name, privacy: .private)` | The protocol of Swift 1 to 4 made each piece a value of the type and joined them; it was marked to be replaced in Swift 3, and SE-0228 replaced it with the calls in Swift 5 |
| Python | `t"..."` (3.14, PEP 750) is a `Template`: its pieces, and each value with the text it was written by and its format; a function takes it and walks it. A `Template` is not a `str`, and code that wants a text makes one from it | The first draft, of August 2024, had tags (`html"..."` calling a function named `html`) and values read lazily; both were dropped in October 2024, for the one prefix `t` |
| JavaScript | A tagged template, ``sql`... ${id}` ``, calls the function `sql` with the pieces, a frozen array that is the same for one place in the code (lit-html keeps its parsed templates by it), and with the values. postgres.js and slonik join one fragment into another | ES2018 let a tag take a piece whose escape is not valid, which ES2015 had refused |
| Java | String Templates, `STR."Hello \{name}"`: a processor written before the template made it | Previewed in JDK 21 and 22 and taken out of JDK 23, to be designed again around a template that APIs take as a value, with no processor written at the place of use |
| Rust | No template a type takes. `format!` is a macro checked when compiled, and since 1.58 a name may stand inside the braces, never a field or a call. Crates use macros: `sqlx::query!` checks a command against the database while compiling, and askama compiles a template of HTML | |
| Go | None: `fmt.Sprintf`, and `?` in `database/sql`. `html/template` finds the place of each value in a template of its own notation when it first runs, and escapes for it: text, an attribute, an address, JavaScript, CSS | Six fixes in 2023 (CVE-2023-24538 to 24540, 29400, 39318 and 39319), each for a value in a script, in a style or in an attribute without quotes |
| Scala | doobie's `sql"... $id"` is a `Fragment`: each value needs a `Put` of its type, or the program does not compile, and fragments join with `++` | |

What SG takes from them, by what they had to take back ([choice
3146](../../decisions/2026-12-08.md#growing-without-breaking)):

- **The type that is asked for picks, never a mark at the place of use.** Java's processor and the tags of PEP 750's
  first draft were both dropped; C#, Swift and the final PEP 750 let the type decide. In SG it is the type of the
  variable, the field or the parameter.
- **A text never becomes a template, and a template never becomes a text by itself.** EF Core's split and CA2254
  both come from a `$"..."` that turned into a `string` before it reached the type. In SG a `$"..."` kept in a
  variable is still a template, and only a function written where it is used, `SqlText.trusted` and its kin, takes a
  text made while the program runs.
- **Calls, each value as itself, no box.** Swift's first protocol and C#'s `FormattableString` were both replaced by
  calls. SG has no overloads, so a value goes as itself to one method with a type parameter, and the `where` of the
  type says which values it takes, as doobie's `Put` does.
- **The values are read once, in order, where the template is written,** as PEP 750 settled after its first draft;
  the one exception is a line of a log that is off, which C#'s handler and SG's `Log` both skip whole, and here a
  function that is lent the template (proposal 7).
- **No value in a script, in a style or in an attribute without quotes,** where Go's escaping took six fixes in one
  year (choice 3143).

## The calls

1. **A type made from a template names `IFromTemplate`, an interface of the language.** *Decided before this page
   was written ([choice 3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)): the
   compiler turns a `$"..."` into calls of the type, one for each piece of text and one for each value, and only the
   compiler makes them; and with slice 1 (choice 3396).* Its members are found by their names and checked by the
   compiler, as `decode` of [`IDecodable`](fields.md#the-two-interfaces) is, since one of them has a `where` of the
   type's own:

   ```sg
   Self begin(TemplateText template)                                    // a function of the type
   void text(ref this, read string piece)
   void value<T>(ref this, read T value, Place place) where T : ...    // the type's own where
   void join(ref this, read Self other, Place place)
   void end(ref this)
   ```

   Every such type writes `text` and `value`; `begin`, `join` and `end` are written by a type that needs them, and a
   call the type does not have is not made. The members are written without `public`, and `public` on one is an
   error: inside its module the type calls them as any method, and outside it only the compiler does, so
   `command.text("drop table orders")` is an error there, and no text made while the program runs reaches a type as
   a piece.

2. **A `$"..."` given where a value of the type is asked for is made into one at once:** a variable, a field or an
   item of the type, an argument, what a function gives back, an arm of `?:`. *Decided with slice 1 (choice 3397).*
   The compiler calls `begin` with the record of the
   template, then `text` for each piece and `value` for each value in the order they are written, then `end`; each
   value is read once, in that order, where the `$"..."` stands. Shown in SG for reading; the compiler makes it as a
   tree:

   ```sg
   var rows = try await db.queryAsync<Order>($"select * from orders where customer = {name} and total > {min}")

   // the argument, as the compiler makes it
   SqlText command = SqlText.begin(template#41)
   command.text("select * from orders where customer = ")
   command.value(name)
   command.text(" and total > ")
   command.value(min)
   ```

   `template#41` is the record of this `$"..."`, a const the compiler makes, as it makes `Order#names`
   ([`fields.md`, proposal 5](fields.md#writing)). A piece is a const and a value is lent, so the template allocates
   nothing; what the type keeps, it keeps in its own fields, by its own allocations (a `SqlText` its values, an
   `HtmlText` its text). A piece that is empty, between two values, is not given. A value may hold `try` and
   `await`, which leave or wait as anywhere in the function. A type without `begin` is not made this way: it is made
   by its own functions, and takes a template through `Template<R>` (proposal 7); a `$"..."` given where it is asked
   for is an error, whose hint names `Template<R>` (choice 3992). A `$"..."` kept in a variable is made where it is
   given later (proposal 9).

3. **The compiler writes two records for each template,** in the read-only data of the program. *Decided with slice
   1 (choices 3398 and 3404).*

   | Record | What it gives |
   |---|---|
   | `TemplateText` | `text()`, the text as written between the quotes, `order {order.id} placed for {customer.id}`, with its widths and letters; `pieces()`, the text before each value and after the last, its escapes read, one more than the values ([choice 4684](../../decisions/2027-01-01.md#a-command-lends-the-pieces-the-program-wrote)); `file()` and `line()`, where it is written |
   | `Place` | `index()`, its number among the values of the template; `written()`, the text its value was written by (`order.id`, `lines.count()`); `width()`; `letter()`, the letter and its number as written (`F2`, empty when none is); `template()`; and `format(value)`, the text `$"{value,8:F2}"` writes of the value at this place, as `print` writes it when no letter is |

   Each is given as the address of its record, one word that owns nothing and is copied, as a `Func` is, so a type
   keeps one in a field (the key of a cache, the template of a line) with no copy and no borrow. They are types of
   the language, which gain members without breaking a type that reads them ([choice
   3147](../../decisions/2026-12-08.md#growing-without-breaking)): the pieces with their escapes read came with the
   first type that asked for them, the `SqlText` of a command; the list of the places comes when a type asks for it,
   and the hash of the text, the same in every build and every run, by which a catalog read at the start finds a
   message without hashing it, with `Message`.

## The values

4. **Each value reaches `value` as itself.** *Decided before this page was written (choice 3137): each value keeps
   its type, a type takes the values it can by `where`, a value it cannot take is an error at the value, and a value
   reaches the type with the text it was written by and its format; and with slice 1 (choice 3399).* `value` has a type parameter, so a copy of it
   is made for each type of value a program gives, and the call goes straight to it: no box, no text made first, no
   table. The `where` names interfaces of the language ([form of `where`](../../rules/types.md#form-of-where)):
   `IFormattable` for the text of a value, `IEncodable` for what it is in [the model of
   `fields.md`](fields.md#the-model), a whole number, a fraction, a text, a list or the fields of a struct. A value
   the `where` refuses is an error at the value, which shows the `where`, as at any call.

   A type of `std` that treats one type of `std` apart tells it by the record of its type, as the items of a request
   are told apart (3094): it is how `HtmlText` knows a `Url` (proposal 13). The answer is known when the copy for
   that type is compiled, and costs nothing while the program runs.

5. **A format is the language's.** *Decided with slice 1 (choice 3400).* A width and a letter after a value are
   checked against its type when the program is compiled, as in any `$"..."`, and the type is given them as written,
   in `place.width()` and `place.letter()`, and applied, in `place.format(value)`. A type whose
   `value` takes no `Place`, `value<T>(ref this, read T value)`, is given neither, and a width or a letter written
   for it is an error where it is written: `SqlText` takes none, since a parameter is not text. A letter that only
   one type takes, `N` in a message ([part 9, proposal 10](localization.md#numbers-dates-and-case)), is that part's
   to decide.

6. **A value of the type itself joins the template.** *Decided before this page was written (choice 3137, as [choice
   3111](../../decisions/2026-12-08.md#commands-of-a-database) has a `SqlText` do), and with slice 1 (choice 3401).* It goes to `join`, not to
   `value`: a `SqlText` adds its text and its values to the command, the places numbered again; a `Url` at the start
   of a `Url` gives the origin and the path the rest goes on from; an `HtmlText` in the text of an element adds its
   markup as it is, escaped already. A type without `join` takes a value of its own type only as any value, if its
   `where` takes it.

## A template lent to a function

7. **`Template<R>` is a template lent to a function, made into an `R` when the function asks for it.** *Built
   before the log ([choice 3973](../../decisions/2026-12-21.md#the-door-of-the-log)), with proposals 8 and 9, and
   decided as it was built ([choices 3988 to 3993](../../decisions/2026-12-21.md#a-template-lent)).* `R` is a struct
   that names `IFromTemplate`. A sketch of the log; the names are [part 17](observability.md#the-log)'s:

   ```sg
   public alias LogText = Template<LogLine>

   public void info(ref this, LogText text) {
       if !this.isOn(LogLevel.Info) {
           return                                  // no value is read, nothing is formatted
       }
       var line = LogLine.at(LogLevel.Info, read this, text.template())
       text.into(ref line)                         // the calls; the values are read now, in order
       this.write(line)
   }
   ```

   It is written as a parameter, of a method of an interface too, and of an async function that is awaited; it is
   given on to another `Template<R>`, as a [lent function](../../rules/types.md#lent-function) is; only a `$"..."`
   gives one, a function cannot keep it, and no task is given one (choice 3988). `template()` gives its record
   without reading a value, so a function may decline by the template too (a line written too often, [part 17,
   proposal 5](observability.md#the-log)). `into(ref r)` makes the calls of proposal 2 on an `R` that exists,
   without `begin`, and reads the values then, each time it is called (choice 3989). A function that never calls
   `into` reads no value of the template, so a call inside it does not run, as in a line of `Log` that is off
   today: this is how a type declines a text before any of it is made (3137).

   A `$"..."` is a `Template<R>` where the parameter says so, and an `R` made at once where it asks for an `R`: the
   function says which, where `Log` says it today by a rule of the compiler, which goes when `Log` takes `LogText`
   (choices 3973 and 3993). A place of a template given as a `Template<R>` is read as a lambda's body: it holds no
   `await`, no `try` and no `return`, since its value is read inside another function, and moves nothing; the hint
   reads the value into a variable before the call (choice 3990). A `Template<R>` given where an `R` is asked for is
   an error whose hint calls `into` (choice 3992). A `Template<R>` is two words, as a lent function is: where its
   values are, and a record the compiler writes for each such `$"..."` with its `TemplateText` and the code of its
   calls, so `into` is one call through it.

8. **A type that grows by templates takes `Template<Self>`:** *Built with proposal 7.*

   ```sg
   public void add(ref this, Template<HtmlText> more) {
       more.into(ref this)
   }
   ```

   `page.add($"<tr><td>{f.id}</td><td>{f.message}</td></tr>")` adds a row to the page in its own block, where
   `page = $"{page}<tr>..."` would copy the whole page for each row. `+=` stays an error on a text ([`+=` on
   text](../../rules/text.md#plus-equals-on-text)) and is one on these types too: one way to add, a method.

9. **A `$"..."` kept in a variable stays a template** (choice 2110). *Built with proposal 7 (choice 3991).* Given
   later where an `R` or a `Template<R>` is asked for, it is made or lent then, with the values the line keeps
   (2343): each place looked at where it is kept, a number copied, any other value lent from where it is. It never
   becomes a `string` on the way, which is where the commands of EF Core lost their parameters.

## A mistake in a template

10. **A value where its type takes none is a mistake of the program.** *Decided with slice 1 (choice 3402).* A template is the same at every run, so a
    value in the host of a `Url`, or inside a `<script>` of an `HtmlText`, is refused at every run, and the first
    run finds it. The type stops the task with a panic that names the file and the line of the template and the
    place, as a link made from a name that no route has does ([part 7, proposal
    14](http-routing.md#links-made-from-a-route)); a test that makes each page and each address once finds them all.
    The compiler cannot find them itself: it would have to run the code of the type, which it does not do (1606), or
    hold a reader of HTML and of addresses of its own beside the readers of `std`, two readers that must always
    agree. A check of every template when the program starts may come later ([below](#what-grows-without-breaking)).

## The five of `std`

11. **`Message` and `LogText` are templates lent to a function:** `alias Message = Template<MessageText>` and
    `alias LogText = Template<LogLine>`, the names of the writers being their parts'. `ctx.text(message)` finds the
    translation by the hash of the template, and makes the text with `into`, through a writer that knows the
    reader's language: each value is written as that language writes it and put where the translation names it
    (`{user.name}`). `Log.info(text)` and the methods of a `Logger` are the sketch of proposal 7, in place of the
    rule of the compiler, and a line is given only as a `$"..."` (*decided when the log was gone over, [choices
    3973 and 3974](../../decisions/2026-12-21.md#the-door-of-the-log); built, [choices 3994 to
    3997](../../decisions/2026-12-21.md#lines-with-fields-loggers-and-json)*). A line of the log that is off and a
    message without a catalog cost what they cost today.

12. **`SqlText` and `Url` are made at once, and kept:** a command put together in parts (choice 3111), an address
    given to the client. *`Url` decided when the client started (choice 3403).*

    - `SqlText`: `value<T>(ref this, read T value) where T : IEncodable`, each value a parameter by its kind in the
      model of `fields.md`, and a struct of the program as JSON ([part 10, proposal 7](sql.md#commands)); no
      `Place`, so no format; `join` adds another's text and values; a text made while the program runs only through
      `SqlText.trusted`.
    - `Url`: `value<T>(ref this, read T value, Place place) where T : IFormattable`, its text encoded for the place
      that the pieces before it give it ([part 14, proposal 4](http-client.md#addresses)): a segment of the path
      with `/` and the other delimiters encoded, a name or a value of the query with `&`, `=`, `+`, `#` and space,
      the fragment. A value in the scheme, the host, the port or the user's part is a mistake of proposal 10, as is a
      width, or a character the fragment may not hold; a letter is taken. A `Url` at the start joins as the origin
      and the path; a `Url` elsewhere is its text, encoded (`?next={url}`). `segment()` and `query()` put an
      address together while the program runs. A value that is a whole segment of the path and is `""`, `.` or
      `..` is a panic, since no encoding keeps a server from reading it as another path, and `segment()` gives it
      back as an error (choice 3409). *Built on 12 December 2026.*

## `HtmlText`

13. **A value of an `HtmlText` is escaped for its place in the page, or refused.** *Decided before this page was
    written ([choice 3143](../../decisions/2026-12-08.md#the-last-measurement-and-html-from-a-template)): text and
    attributes in quotes by entities, `href` and `src` a `Url` alone, and no value in a script, a style, an
    attribute `on...` or one without quotes; its details are this page's.* `HtmlText` reads its pieces as they come,
    as a browser reads a page, and knows the place of each value:

    | The place of the value | What is written |
    |---|---|
    | The text of an element (`<td>{f.message}</td>`), `<title>` and `<textarea>` too | Its text, with `&`, `<`, `>`, `"` and `'` as entities |
    | The value of an attribute in quotes (`title="{name}"`, `alt='{alt}'`) | The same |
    | The value of an attribute that holds an address (`href`, `src`, `action`, `formaction`, `cite`, `poster`) | At its start, a `Url` alone, which is `http` or `https` by its type; after a start the template writes (`href="/orders/{id}"`), the value encoded for its place in the address, as a `Url` encodes it; in the host, nothing |
    | `<script>`, `<style>`, an attribute `on...`, the attribute `style`, an attribute without quotes, the name of a tag or of an attribute, a comment | Nothing: a mistake of proposal 10 |
    | A value of `HtmlText` itself | In the text of an element, its markup as it is; anywhere else, nothing |

    It is a small part of what Go's `html/template` does, with no engine of views (3143): no JavaScript and no CSS
    made from values, the places where Go took six fixes in 2023. A script that needs a value reads it from an
    attribute in quotes of an element, `data-order="{order.id}"`, which the entities make safe. `style` joins 3143's
    list, since its value is CSS as a `<style>` is. A path made from a route ([part 7, proposal
    14](http-routing.md#links-made-from-a-route)) is a text today, which this table refuses at the start of an
    address; the type it is given, so that a page links to its own routes, is decided with that part.

14. **Each template of an `HtmlText` ends where it started,** in the text of an element: a template that leaves a
    tag, an attribute or a comment open is a mistake of proposal 10, so that a row added by `add` cannot leave the
    rest of the page inside an attribute. `end` checks it.

15. **The fortunes of TechEmpower, as SG writes them:**

    ```sg
    HtmlText page = $"""
        <!DOCTYPE html><html><head><title>Fortunes</title></head><body><table>
        <tr><th>id</th><th>message</th></tr>
        """
    for fortune in fortunes {
        page.add($"<tr><td>{fortune.id}</td><td>{fortune.message}</td></tr>")
    }
    page.add($"</table></body></html>")
    ```

    The message `<script>alert("This should not be displayed in a browser alert box.");</script>` is written as
    text, `&lt;script&gt;alert(&quot;This should ...`, and the page is one block that grows, written to the answer
    once.

## Not taken

- **A mark at the place of use** (`sql"..."`, Java's `STR.`, the tags of JavaScript and of PEP 750's first draft):
  the type that is asked for picks.
- **Overloads of `value` by the type of a value** (Swift, C#): a type has one method of a name (2908). One `value`
  with a type parameter, and inside `std` the record of a type.
- **Values boxed as one interface** (C#'s `FormattableString`): each value keeps its type.
- **Values read late everywhere** (PEP 750's first draft): only a `Template<R>` reads them when its function asks.
- **Arguments of the call given to the type** (C#'s `InterpolatedStringHandlerArgument`): a function that needs its
  own values to make an `R` takes a `Template<R>` and makes the `R` itself.
- **The places checked when the program is compiled** (proposal 10): the compiler runs no code of a type (1606), and
  a second reader of HTML in the compiler would have to agree with the one in `std`.
- **JavaScript and CSS made from values** (Go's `html/template`), and **an engine of views** (Razor): 3143.
- **`+=` on a type made from templates:** `add` (proposal 8).

## What grows without breaking

- **A new call of `IFromTemplate`** is a member a type may leave out, as `join` and `end` are, so a type written
  before it is not called and still compiles.
- **More about a place or a template** (an alignment of its own, the column of the template) is a field of `Place`
  or of `TemplateText`, structs of `std` (3147).
- **A check of every template when the program starts:** a function `check(TemplateText template)` of a type, called
  for each template the program gives it before `main` runs, so that a mistake of proposal 10 stops the program at
  its start rather than at the first run of its line; a member a type may leave out.
- **More types of `std` that a type treats apart,** each inside the type, by the record of a type. A `Uuid` or a
  `decimal` in a command needs none: each is a kind of its own in [the model of
  `fields.md`](fields.md#kinds-of-their-own), which `SqlText` reads by its `where`.
- **The record of a type for a program's own types,** should a package's type need to tell types apart as `std`
  does.
- **A letter that only one type takes,** as `N` in a message.

## What the language gains

- `IFromTemplate`, an interface of the language whose members are found by their names and, outside the package of
  the type, called by the compiler alone (proposal 1), and a `$"..."` made at once into a type that has it (proposal
  2).
- `TemplateText` and `Place`, records the compiler writes in the read-only data, given as one word each (proposal
  3).
- `value` with a `where` of the type's own (proposal 4), the format given or refused (proposal 5), and `join`
  (proposal 6).
- `Template<R>`, a template lent to a function and made when it asks, whose values are read then (proposal 7); a
  kept `$"..."` stays a template (proposal 9).

## What it costs, and how it is measured

- **A template made at once** is its calls and nothing else: measured against the same calls written by hand, which
  it is to equal, with the same `$"..."` made into a `string` beside them, to show what keeping the values apart
  saves or costs.
- **A template lent** is two words and one call through its record for `into`, and a function that declines is a
  test and a return: measured as a line of the log that is off, against `Log.debug` today, on 100,000,000 lines.
- **The records:** the text of each template, its pieces and its places, in the read-only data; measured as the
  growth of a program with 1,000 lines of log.
- **A program that gives no `$"..."` to a type** is compiled to the same C as before, compared on the tests of text.
- **At the end** ([`benchmarks.md`](benchmarks.md)): fortunes with `HtmlText` against Go's `html/template` and
  ASP.NET Core's Razor, and a command with `SqlText` against Npgsql's with parameters.

## The slices

1. **Made at once.** *Built (choice 3392).* `IFromTemplate`, its members found and checked, the two records, a
   `$"..."` made at once, `join`, a format given or refused, and the errors of a value the `where` refuses and of a
   member called outside the module of its type; interpreted and compiled. The rules of text and of types, the
   pages of the site and the page from Rust to SG gain it.
2. **Lent.** *Built ([choices 3988 to 3993](../../decisions/2026-12-21.md#a-template-lent)), before the log
   ([choice 3973](../../decisions/2026-12-21.md#the-door-of-the-log)).* `Template<R>`: given on, `template()`,
   `into`, the values read then, `await` and `try` refused in its places, and a kept `$"..."` made later;
   interpreted and compiled. The rule of the compiler of 1447 goes with the log, as `Log` takes `LogText` (3993).

Each type of `std` comes with its part: `Message` with part 9, `SqlText` with part 10, `Url` with part 14, `LogText`
and `Log` with the door of the log (3985), and `HtmlText` with the first part that writes a page, at the latest
the fortunes of part 18. Each slice is tested interpreted and compiled, under the sanitizers, and measured before
and after, the two taken in turns.
