("(" @open
  ")" @close)

("[" @open
  "]" @close)

("{" @open
  "}" @close)

; Type parameters and arguments. Comparison operators are separate
; `binary_operator` nodes, so they never match here.
("<" @open
  ">" @close)

(annotation
  "#[" @open
  "]" @close)

; `vector[` and `vector<` are single tokens.
((vector_expression
  "vector[" @open
  "]" @close)
  (#set! rainbow.exclude))

((vector_expression
  "vector<" @open
  ">" @close)
  (#set! rainbow.exclude))

(lambda_bindings
  "|" @open
  "|" @close)

(function_type_parameters
  "|" @open
  "|" @close)
