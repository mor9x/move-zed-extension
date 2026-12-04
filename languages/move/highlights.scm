; Highlights for Move, written against the grammar in MystenLabs/sui
; (external-crates/move/tooling/tree-sitter).
;
; Zed colors a capture with the theme key that is its longest dot-separated
; prefix (`type.builtin` falls back to `type`), and when two captures start at
; the same position the later pattern wins. So general patterns come first and
; the more specific ones below override them.

; Identifiers (general fallbacks)

(identifier) @variable

(variable_identifier) @variable

(module_identifier) @namespace

; Macro arguments and lambdas: `$x`, `$f`

"$" @variable.special

(module_access
  "$"
  member: (identifier) @variable.special)

(function_parameter
  "$"
  name: (variable_identifier) @variable.special)

; Types

(apply_type
  (module_access
    member: (identifier) @type))

; A two-segment path followed by type arguments (`coin::Coin<SUI>`,
; `vector::empty<u8>()`) parses as a module identity with no member, so its
; second segment is the type or function name.
(apply_type
  (module_access
    (module_identity
      module: (module_identifier) @type)
    .))

((apply_type
  (module_access
    member: (identifier) @type.builtin))
  (#eq? @type.builtin "vector"))

[
  (struct_identifier)
  (enum_identifier)
  (type_parameter_identifier)
] @type

(primitive_type) @type.builtin

[
  "vector["
  "vector<"
] @type.builtin

(ability) @type.builtin

; Functions

(function_identifier) @function

(macro_function_definition
  name: (function_identifier) @function.special)

(function_parameter
  name: (variable_identifier) @variable.parameter)

(lambda_binding
  (bind_var
    (variable_identifier) @variable.parameter))

(lambda_binding
  (mut_bind_var
    (bind_var
      (variable_identifier) @variable.parameter)))

; Constants. In value position an uppercase name is a constant
; (`EInsufficient`, `MAX_ITEMS`); calls, packs and unpacks override this below.

(constant_identifier) @constant

(name_expression
  access: (module_access
    member: (identifier) @constant)
  (#match? @constant "^[A-Z]"))

; Named address values: `@my_pkg`
(module_access
  "@"
  member: (identifier) @constant)

; Calls

(call_expression
  (name_expression
    access: [
      (module_access
        member: (identifier) @function)
      (module_access
        (module_identity
          module: (module_identifier) @function)
        .
        (type_arguments)
        .)
    ]))

(macro_module_access
  access: [
    (module_access
      member: (identifier) @function.special)
    (module_access
      (module_identity
        module: (module_identifier) @function.special)
      .)
  ])

(macro_module_access
  "!" @function.special)

; Structs: `Point(1, 2)`, `Wallet { .. }`, `let S { f } = s`

((call_expression
  (name_expression
    access: [
      (module_access
        member: (identifier) @type)
      (module_access
        (module_identity
          module: (module_identifier) @type)
        .
        (type_arguments)
        .)
    ]))
  (#match? @type "^[A-Z]"))

([
  (pack_expression)
  (bind_unpack)
]
  (name_expression
    access: [
      (module_access
        member: (identifier) @type)
      (module_access
        (module_identity
          module: (module_identifier) @type)
        .
        (type_arguments)
        .)
    ]))

; Enum variants: definitions and `Enum::Variant` uses

(variant_identifier) @variant

(name_expression
  access: (module_access
    module: (module_identifier) @type
    member: (identifier) @variant)
  (#match? @type "^[A-Z]"))

(name_expression
  access: (module_access
    (module_identity
      module: (module_identifier) @type)
    member: (identifier) @variant)
  (#match? @type "^[A-Z]"))

(module_access
  enum_name: (identifier) @type
  variant: (identifier) @variant)

; Fields

(field_identifier) @property

(dot_expression
  access: (name_expression
    access: (module_access
      member: (identifier) @property)))

; Uses: imported members are functions or, when capitalized, types

(use_member
  member: (identifier) @function)

(use_member
  alias: (identifier) @function)

((use_member
  member: (identifier) @type)
  (#match? @type "^[A-Z]"))

((use_member
  alias: (identifier) @type)
  (#match? @type "^[A-Z]"))

(use_member
  module: (identifier) @namespace)

; `use a::m::{Self as alias}` names the module
((use_member
  member: (identifier) @_self
  alias: (identifier) @namespace)
  (#eq? @_self "Self"))

; `use std::{coin, object as obj}` imports modules
(use_module_members
  address: (_)
  use_member: (use_member
    .
    member: (identifier) @namespace))

(use_module_members
  address: (_)
  use_member: (use_member
    .
    member: (identifier)
    alias: (identifier) @namespace))

(use_fun
  .
  (module_access
    member: (identifier) @function))

(use_fun
  .
  (module_access
    (module_identity
      module: (module_identifier) @function)
    .))

(use_fun
  alias: (module_access
    member: (identifier) @type))

(use_fun
  alias: (module_access
    (module_identity
      module: (module_identifier) @type)
    .))

(friend_access
  local_module: (identifier) @namespace)

; Labels

(label) @label

(label
  (identifier) @label)

; Literals

(num_literal) @number

(address_literal) @number

(bool_literal) @boolean

[
  (string_literal)
  (byte_string_literal)
  (hex_string_literal)
] @string

; Comments

[
  (line_comment)
  (block_comment)
] @comment

((line_comment) @comment.doc
  (#match? @comment.doc "^///([^/]|$)"))

((block_comment) @comment.doc
  (#match? @comment.doc "^/\\*\\*[^/]"))

; Keywords

[
  "abort"
  "as"
  "break"
  "const"
  "continue"
  "else"
  "entry"
  "enum"
  "extend"
  "friend"
  "fun"
  "has"
  "if"
  "let"
  "loop"
  "macro"
  "match"
  "module"
  "mut"
  "native"
  "package"
  "phantom"
  "public"
  "return"
  "struct"
  "use"
  "while"
] @keyword

(move_or_copy_expression
  [
    "move"
    "copy"
  ] @keyword)

([
  (identifier)
  (module_identifier)
] @keyword
  (#eq? @keyword "Self"))

; Operators

[
  (binary_operator)
  (unary_op)
  (imm_ref)
] @operator

(mut_ref
  "&" @operator)

[
  "="
  "=>"
  "->"
  "@"
  ".."
  "*"
  "+"
] @operator

(or_bind_list
  "|" @operator)

; Punctuation

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

(type_arguments
  [
    "<"
    ">"
  ] @punctuation.bracket)

(type_parameters
  [
    "<"
    ">"
  ] @punctuation.bracket)

(vector_expression
  ">" @punctuation.bracket)

(lambda_bindings
  "|" @punctuation.bracket)

(function_type_parameters
  "|" @punctuation.bracket)

[
  "."
  ","
  ";"
  ":"
  "::"
] @punctuation.delimiter

; Annotations: `#[test]`, `#[expected_failure(abort_code = EFoo)]`

(annotation
  [
    "#["
    "]"
  ] @attribute)

(annotation_expr
  name: (identifier) @attribute)

(annotation_list
  name: (identifier) @attribute)

; `#[allow(unused_const, unused_variable)]`: later items can parse as paths
(annotation_list
  (module_access
    member: (identifier) @attribute))

; `location = pkg::module`, `abort_code = module::ECode`
(annotation_expr
  (module_access
    member: (identifier) @namespace))

(annotation_expr
  (module_access
    member: (identifier) @constant)
  (#match? @constant "^[A-Z]"))
