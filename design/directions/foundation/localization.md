# Messages in the language of the reader

*Part 9 of [the foundation](README.md), added by choice
[3081](../../decisions/2026-12-07.md#attributes-of-a-field-for-json). Written on 8 December 2026, before any of it is
built. Nothing here is decided until the part starts and this page is gone over together (choice
[3069](../../decisions/2026-12-07.md#the-tagline-and-the-foundation)); the proposals are numbered on this page, and
get the numbers of choices then. What 3081 decided stays: a catalog for each language, the language chosen from
`Accept-Language`, plural rules after CLDR, and the text of a message as its key. Some were decided before the part
started, on 8 December 2026, each marked where it stands: `Message` in the language (proposals 1 to 4, choice
3107), catalogs in gettext's `.po` alone (proposals 5 and 6, choice 3108), and the case of a text in a language
(proposal 11, choice 3109).*

**On this page:** [What it is for](#what-it-is-for) · [Where SG stands](#where-sg-stands) ·
[How others do it](#how-others-do-it) · [A message](#a-message) · [Catalogs](#catalogs) ·
[Plurals](#plurals) · [The language of a request](#the-language-of-a-request) ·
[Numbers, dates and case](#numbers-dates-and-case) · [Not taken](#not-taken) ·
[What the language gains](#what-the-language-gains) · [What it costs](#what-it-costs-and-how-it-is-measured) ·
[The slices](#the-slices)

## What it is for

A program read by people of several languages writes each message once, in English, and is read in the reader's:
the errors of a form, the subject of an email, a line of a page, `1 order` and `5 orders` and the three forms of
Polish. A message written as code (`$"{count} orders were placed"`) cannot be translated, since by the time it is a
text its parts are gone; a message looked up by a key (`orders.placed`) has to be written twice, once as the key
and once in a file, and the code no longer says what it shows.

The aim: a message written in the code as it reads in English, which is its key; catalogs in the format a
translator's tools read and write; plural forms by the rules of each language; the reader's language found from the
request; every translation checked when the program starts, so that a `{name}` written wrong in Turkish is found
before a Turk reads it; and a program with no catalog that pays nothing.

## Where SG stands

- Every message of SG is English (choice 3080), and the errors of reading are values with a code, a path and an
  English message (3079), which [part 6](http-framework.md#errors) puts in the problems it answers.
- `$"..."` is checked where it is compiled and gives a value that writes itself, `IFormattable`
  ([text formatting](../../rules/text.md#text-formatting)); its template is not kept apart from its arguments.
- `toUpper` and `toLower` follow no language, and the Turkish and Azeri mappings were left for later
  ([the case of a text](../../rules/text.md#the-case-of-a-text)); a number is written one way on every machine.
- There is no catalog, no plural rule and no choice of a language.

## How others do it

| | The key | Catalogs | Plurals | The language of a request |
|---|---|---|---|---|
| ASP.NET Core | `IStringLocalizer["Hello, {0}"]`: the English text is the key, and a missing translation gives it back | `.resx` files, a file for each class and language | None of its own: a key for each form, chosen by the program | `RequestLocalization`: the query, a cookie, `Accept-Language`, in that order, among the languages the program names |
| gettext | `_("Hello, %s")`: the text is the key, with a context (`pgettext`) for one text of two meanings | `.po` files, read and written by every tool of translators | `ngettext`, the forms of a language by a formula in the catalog's header | The program's |
| Go, `golang.org/x/text` | A text, or an ID | Catalogs built in code or generated | `plural.Selectf`, by CLDR | `language.Matcher` over `Accept-Language` |
| Swift | `Text("Hello, \(name)")`: the interpolation is made a key, `Hello, %@`, by the type it is given to | String catalogs (`.xcstrings`), filled by Xcode from the code | By CLDR, in the catalog | The system's |
| Fluent (Mozilla), ICU MessageFormat | An ID | `.ftl` files; ICU's in any store | Inside the message, by CLDR (`{n, plural, one {...} other {...}}`) | The program's |

SG takes the English text as the key from gettext and ASP.NET Core, and gettext's `.po` as the one format of a
catalog; Swift's interpolation made a key by the type it is given to, so that a message is written as any
formatted text; CLDR's plural rules, as Go, Swift and ICU follow them; and ASP.NET Core's order of where a
request's language comes from.

## A message

*Proposals 1 to 4 were decided before the part started ([choice
3107](../../decisions/2026-12-08.md#messages-and-their-catalogs)): the language gains `Message`.*

1. **A message is a formatted text given to `Message`.** A parameter of the type `Message` takes `$"..."` and keeps
   its template apart from its arguments, as Swift's `LocalizedStringKey` keeps `Hello, \(name)`:

   ```sg
   var line = ctx.text($"Hello, {user.name}. Your order {order.id} is on its way.")
   ```

   The template, `Hello, {user.name}. Your order {order.id} is on its way.`, is the key, and the names in its
   braces are what a translator moves about: `Merhaba {user.name}, {order.id} numaralı siparişiniz yolda.` A place
   whose value is a name or a field of one is named by it; one whose value is a call or an operation is named by
   its number (`{0}`); a width and a letter (`{price:F2}`) stay in the key. Without a catalog for the reader's
   language, the message is written as the `$"..."` would be, so a program with none behaves as before.

2. **Two meanings of one text take a context:** `ctx.textIn("menu", $"Open")` and `ctx.textIn("state", $"Open")`
   are two keys, gettext's `pgettext`; a translator sees the context beside the text.

3. **The compiler lists every message.** A `$"..."` given to `Message` is known where it is compiled, so
   `sg messages` writes the list of a program's messages, with the file and line of each, and updates each
   catalog: new messages added untranslated, those no longer in the code marked, as `xgettext` and `msgmerge` do
   from source and Xcode does for its catalogs. The standard messages of `std` (3080) are among them, so a
   program translates the errors of reading in its own catalogs.

4. **A translator of a program.** `Messages`, read at the start from the catalogs, gives `text(read Language,
   Message)` and `plural(...)`; the context of a request lends the app's and the request's language as
   `ctx.text(...)` (proposal 9), and a program with no request (a job that sends emails) uses it with the user's
   language. The standard messages that part 6 puts in its problems are translated the same way.

## Catalogs

*Proposals 5 and 6 were decided before the part started ([choice
3108](../../decisions/2026-12-08.md#messages-and-their-catalogs)): a catalog has one format, gettext's `.po`.*

5. **A catalog is gettext's `.po`, a file for each language,** `messages/tr.po`, the format the tools of
   translators read and write (Poedit, Weblate, Crowdin, Lokalize):

   ```po
   msgid ""
   msgstr ""
   "Language: tr\n"
   "Content-Type: text/plain; charset=UTF-8\n"
   "Plural-Forms: nplurals=2; plural=(n != 1);\n"

   #. The line under an order on its page.
   #: shop/orders.sg:42
   msgid "Hello, {user.name}. Your order {order.id} is on its way."
   msgstr "Merhaba {user.name}, {order.id} numaralı siparişiniz yolda."

   #: shop/orders.sg:57
   msgid "{count} order was placed"
   msgid_plural "{count} orders were placed"
   msgstr[0] "{count} sipariş verildi"
   msgstr[1] "{count} sipariş verildi"

   #: shop/menu.sg:12
   msgctxt "menu"
   msgid "Open"
   msgstr "Aç"
   ```

   What gettext has is taken as it is: `msgctxt` is the context of proposal 2; `#:` the file and line of each place
   a message is written; `#.` a note for the translator; and `#, fuzzy` a translation that `sg messages` guessed for
   a message that changed, not used until a translator takes the mark away, as `msgfmt` leaves it out. `sg messages`
   writes the catalogs and updates them from the code, as `msgmerge` does. A plural's `msgstr[0]`, `msgstr[1]` and
   on are the forms of CLDR's categories that the language has, in CLDR's order (`zero`, `one`, `two`, `few`,
   `many`, `other`), and the header's `Plural-Forms` must say the same: its formula, tried on CLDR's own examples of
   each category, gives each its place, or the catalog is an error at the start that writes the header CLDR gives. A
   catalog that `sg messages` begins has that header, so the tools show the translator CLDR's forms: Polish has
   four, `other` for a fraction, where catalogs written by hand often have three. A message missing from a catalog
   is written in English, and `sg messages` lists what each catalog misses. `std` reads `.po` with a reader of its
   own, small, as strict as the reader of settings; a catalog is never JSON, whose comments only the files of
   settings take ([part 6, proposal 24](http-framework.md#settings)).

6. **Every catalog is checked when the program starts,** as its settings are ([part 6, proposal
   25](http-framework.md#settings)): each translation names the places its key names and no other (a `{nmae}` in
   Turkish is an error, with the file, the key and the name), a plural has every form its language needs, and the
   text is UTF-8 with no character that turns the text around unless its language writes from the right. An error
   ends the program with 1 before it listens, so a catalog a translator broke is found at the deployment and not
   by a reader. A catalog is read once, as settings are.

## Plurals

7. **Plural forms by CLDR's rules.** `ctx.plural(count, $"{count} order was placed", $"{count} orders were
   placed")` takes the English forms, one and other; a catalog gives the forms of its language by CLDR's categories
   (`zero`, `one`, `two`, `few`, `many`, `other`): Japanese has `other` alone, Turkish and English `one` and
   `other`, Polish `one`, `few`, `many` and `other`, Arabic all six. The rules of each language are code made from
   CLDR's data, for the languages a program has catalogs for, so a program with English and Turkish carries two
   short functions. A number with a fraction (`1.5 kilometres`) is placed by the same rules, which take its
   fraction into account; an ordinal (`1st`, `2nd`) takes CLDR's ordinal rules, `ctx.ordinal(...)`.

## The language of a request

8. **The language is one of the program's, found in order:** a value the program names in the route or the query
   (`?lang=tr`), off unless named; a cookie (`lang`); the user's own choice, when a link has set it; then
   `Accept-Language`, each language by its weight, matched by BCP 47's lookup (`pt-BR` falls back to `pt`, never
   to `es`); then the program's default. Only the languages it has catalogs for are taken, ASP.NET Core's
   `SupportedUICultures`; a header of more than 16 languages, or a tag longer than 35 characters, is read up to
   that and the rest passed over, since the header is input from outside.

9. **`RequestLanguage`, a link of part 8,** finds it, sets `ctx.language`, and says it on the answer
   (`content-language`) with `vary: accept-language` when the header chose it, so that a cache in front keeps one
   copy for each language. Without the link, `ctx.language` is the program's default.

## Numbers, dates and case

10. **A number or a date in a message is written as its reader writes it:** `{total:N2}` in a message read in
    Turkish is `1.234,50`, in English `1,234.50`; a date by the patterns and the names of months and days of the
    language (`8 Aralık 2026`). The data comes from CLDR, for the languages a program has catalogs for. Outside a
    message, `$"..."` writes as it does today, one way on every machine: a program's numbers never change with
    the machine it runs on, where C#'s follow the culture of the machine unless told otherwise.

11. **The case of a text in a language.** *Decided before the part started ([choice
    3109](../../decisions/2026-12-08.md#messages-and-their-catalogs)).* `toUpperIn(read Language)`, `toLowerIn`
    and `equalsIgnoreCaseIn` take the mappings of Turkish and Azeri (`i` to `İ`, `ı` to `I`) and of Lithuanian,
    from Unicode's `SpecialCasing`, which [the case of a text](../../rules/text.md#the-case-of-a-text) left for
    later: `"DIŞ".toLowerIn(read tr)` is `dış`, where `toLower` gives `diş`. `toUpper` and `toLower` stay as they
    are, one answer everywhere, so that a name of a protocol or a key is never turned by a language.

## Not taken

- **The culture of the machine as a default** (C#'s `CurrentCulture`): a program writes the same on every machine,
  and the reader's language is said, never found in the environment of the process.
- **Keys that are not the text** (`orders.placed`, Fluent's IDs, `.resx` names): the code would no longer say what
  the reader sees, and every message would be written twice.
- **Messages with logic inside** (ICU's `select`, Fluent's selectors and terms): a choice of a form beyond the plural
  is two messages chosen by the code, where it can be read and tested.
- **Sorting by a language** (CLDR's collation, `ç` after `c` in Turkish): its tables are large and their use is
  narrow; a program sorts by code points, and it waits for a program that asks.
- **ICU as a library of the system:** its size, and an answer that changes with the version of the system; the
  rules a program needs are made from CLDR's data into its code.
- **Catalogs fetched or changed while the program runs:** read once, as settings.
- **Catalogs of JSON** (with `sg messages` writing `.po` beside them): two formats of one catalog, the program's
  and the translator's, to keep in step; `.po` is the one every tool of translators reads.

## What the language gains

- **`Message`** (choice 3107): a formatted text given to a parameter of this type keeps its template, a const, and
  its arguments apart, and the compiler lists every such text of a program (proposals 1 and 3). It is the first use
  of the template ([choice 3137](../../decisions/2026-12-08.md#a-template-one-feature-for-texts-kept-apart)), a
  feature of the language with [a page of its own](template.md), which [`SqlText`](sql.md#commands), `Url`,
  `LogText` and `HtmlText` take too, and a program's own types after them. The template's hash is a const too, so a
  lookup hashes nothing while the program runs.
- Nothing else: catalogs and their reader of `.po`, plural rules, the choice of a language and the formats of
  numbers are code of `std`, the code of a language made from CLDR's data when `std` is built.

## What it costs, and how it is measured

- **A message without a catalog** costs what its `$"..."` costs: measured against the same `$"..."` written
  without `Message`.
- **A message translated:** a lookup by the hash made when the program was compiled, then the formatting; measured
  against .NET's `IStringLocalizer` and Go's `x/text` on the same catalog of a thousand messages.
- **Memory and size:** the catalogs held, and the code of the rules of each language a program carries; a program
  of English and Turkish against one of English alone.
- **The start:** a catalog of 10,000 messages read and checked.

## The slices

1. **Messages and catalogs:** `Message` in the language, `Messages`, the reader of `.po`, catalogs checked at the
   start, `sg messages` with its list and its updates.
2. **Plurals** and ordinals by CLDR.
3. **The language of a request:** `RequestLanguage`, `Accept-Language` matched, `ctx.text`, and the problems of
   part 6 translated.
4. **Numbers and dates in messages,** and the case of a text in a language.

Each slice is tested interpreted and compiled, under the sanitizers; `Accept-Language` and the catalogs are fuzzed;
each is measured before and after, the two taken in turns.
