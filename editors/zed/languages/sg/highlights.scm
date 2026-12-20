; Highlights for SG, with the capture names Zed's themes know
; (https://zed.dev/docs/extensions/languages). The patterns go from the general to the
; particular: where two of them capture the same node, the later one holds.

; ---------------------------------------------------------------------------------------------
; Names
; ---------------------------------------------------------------------------------------------

(identifier) @variable

(field_identifier) @property

(type_identifier) @type

(primitive_type) @type.builtin

; `decimal`, a number type of the language that the grammar reads as a name: as a type, and
; in front of its functions and constants (`decimal.parse(text)`, `decimal.MaxValue`).
((type_identifier) @type.builtin
  (#eq? @type.builtin "decimal"))

(member_expression
  object: (identifier) @type.builtin
  (#eq? @type.builtin "decimal"))

(this) @variable.special

(wildcard_pattern) @variable.special

(label) @label

; `this` where the grammar reads a plain name (`from this`), and `_` that drops a value.
((identifier) @variable.special
  (#any-of? @variable.special "this" "_"))

(parameter
  name: (identifier) @variable.parameter)

(lambda
  parameters: (identifier) @variable.parameter)

(lambda_parameters
  (identifier) @variable.parameter)

; Functions, where they are declared and where they are called.
(function_declaration
  name: (identifier) @function.definition)

(function_signature
  name: (identifier) @function.definition)

(call_expression
  function: (identifier) @function)

(call_expression
  function: (member_expression
    property: (field_identifier) @function.method))

(reversed_range_expression
  method: (field_identifier) @function.method)

; The declaration an example is of, `test half` and `test Path.join`: a function or a method,
; unless the rule of capitals below makes it a type, a const or a static.
(example_name
  name: (identifier) @function)

; Types, variants, consts and statics are written in PascalCase, and everything else is not:
; `sg fmt` holds the rule. So a name with a capital letter is one of them wherever it stands,
; `Ok(value)`, `FileKind.File` and `BlockSize` among them.
((identifier) @type
  (#match? @type "^[A-Z]"))

((field_identifier) @type
  (#match? @type "^[A-Z]"))

(enum_variant
  name: (identifier) @type)

; A struct where it is declared. Where it is used the grammar cannot tell it from another type;
; the language server can, and names it a `struct`, which Zed gives the same style. A theme with
; no colour for `type.struct` takes the one of `type`.
(struct_declaration
  name: (type_identifier) @type.struct)

(extern_struct_declaration
  name: (type_identifier) @type.struct)

; `assert(...)` and `embed(...)` are words of the language, written like calls.
((call_expression
  function: (identifier) @keyword)
  (#any-of? @keyword "assert" "embed"))

; ---------------------------------------------------------------------------------------------
; Words
; ---------------------------------------------------------------------------------------------

[
  "alias"
  "align"
  "assert"
  "async"
  "atomic"
  "checked"
  "const"
  "distinct"
  "enum"
  "export"
  "extern"
  "flags"
  "from"
  "interface"
  "locked"
  "new"
  "open"
  "packed"
  "public"
  "raw"
  "read"
  "readonly"
  "ref"
  "share"
  "shared"
  "skip"
  "static"
  "struct"
  "test"
  "union"
  "use"
  "var"
  "vector"
  "weak"
  "where"
] @keyword

[
  "as"
  "await"
  "break"
  "cancelled"
  "continue"
  "else"
  "ended"
  "for"
  "if"
  "in"
  "is"
  "lock"
  "match"
  "not"
  "or"
  "return"
  "select"
  "try"
  "unsafe"
  "when"
  "while"
  "with"
  "yield"
] @keyword.control

; ---------------------------------------------------------------------------------------------
; Values written out
; ---------------------------------------------------------------------------------------------

[
  (integer_literal)
  (float_literal)
] @number

(boolean_literal) @boolean

(null_literal) @constant.builtin

[
  (string_literal)
  (interpolated_string)
  (raw_string_literal)
  (interpolated_raw_string)
  (char_literal)
] @string

(escape_sequence) @string.escape

; `{value,8:X2}` inside a text: what is between the braces is code again.
(interpolation) @embedded

(format_specifier) @string.special

(comment) @comment

; ---------------------------------------------------------------------------------------------
; Signs
; ---------------------------------------------------------------------------------------------

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

(type_arguments
  "<" @punctuation.bracket
  ">" @punctuation.bracket)

(type_parameter_list
  "<" @punctuation.bracket
  ">" @punctuation.bracket)

(source_parameters
  "<" @punctuation.bracket
  ">" @punctuation.bracket)

; The braces of a value inside a text stand out from the text.
(interpolation
  "{" @punctuation.special
  "}" @punctuation.special)

[
  ","
  "."
  ":"
] @punctuation.delimiter

; `{value:X2}`: the colon belongs to the format.
(interpolation
  ":" @string.special)

[
  "!"
  "!="
  "%"
  "%="
  "&"
  "&&"
  "&="
  "*"
  "*="
  "+"
  "+="
  "-"
  "-="
  ".."
  "..="
  "/"
  "/="
  "<<"
  "<<="
  "<="
  "="
  "=="
  "=>"
  ">="
  ">>"
  ">>="
  "?"
  "?."
  "??"
  "^"
  "^="
  "|"
  "|="
  "||"
  "~"
] @operator

(binary_expression
  operator: [
    "<"
    ">"
  ] @operator)

(conditional_expression
  ":" @operator)

(variadic_parameter) @operator
