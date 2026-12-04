(annotation) @annotation

(line_comment) @annotation

; Top-level modules only: the module inside `extend module` is listed by the
; next pattern.
(source_file
  (module_definition
    "module" @context
    module_identity: (_) @name) @item)

(module_extension_definition
  "extend" @context
  module: (module_definition
    "module" @context
    module_identity: (_) @name)) @item

(function_definition
  (modifier)* @context
  "fun" @context
  name: (_) @name
  body: (block
    "{" @open
    "}" @close)) @item

(macro_function_definition
  (modifier)* @context
  "macro" @context
  "fun" @context
  name: (_) @name
  body: (block
    "{" @open
    "}" @close)) @item

(native_function_definition
  (modifier)* @context
  "fun" @context
  name: (_) @name) @item

(struct_definition
  "public"? @context
  "struct" @context
  name: (_) @name) @item

(native_struct_definition
  "public"? @context
  "native" @context
  "struct" @context
  name: (_) @name) @item

(enum_definition
  "public"? @context
  "enum" @context
  name: (_) @name) @item

(variant
  variant_name: (_) @name) @item

(field_annotation
  field: (_) @name
  ":" @context
  type: (_) @context) @item

(constant
  "const" @context
  name: (_) @name) @item
