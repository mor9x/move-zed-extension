; Local scopes, definitions and references (tree-sitter `@local.*` captures).
; Zed does not load this file; other tree-sitter tools can.

; Scopes

[
  (module_body)
  (block)
  (lambda_expression)
  (match_arm)
] @local.scope

; Definitions

(function_parameter
  name: (variable_identifier) @local.definition)

(let_statement
  binds: (bind_list
    (bind_var
      (variable_identifier) @local.definition)))

(let_statement
  binds: (bind_list
    (mut_bind_var
      (bind_var
        (variable_identifier) @local.definition))))

(lambda_binding
  (bind_var
    (variable_identifier) @local.definition))

(bind_field
  (bind_list
    (bind_var
      (variable_identifier) @local.definition)))

(match_arm
  (bind_list
    (bind_var
      (variable_identifier) @local.definition)))

; References

(name_expression
  access: (module_access
    .
    member: (identifier) @local.reference
    .))
