; Move unit tests: a function annotated with `#[test]` or `#[random_test]`,
; alone or with other items (`#[test, expected_failure]`), possibly followed by
; more annotations and comments. The function name is exposed to tasks as
; $ZED_CUSTOM_test_name.
((annotation
  (annotation_item
    [
      (annotation_expr
        name: (identifier) @_attribute)
      (annotation_list
        name: (identifier) @_attribute)
    ])
  (#any-of? @_attribute "test" "random_test")) @_start
  .
  [
    (annotation)
    (newline)
    (line_comment)
    (block_comment)
  ]*
  .
  (function_definition
    name: (function_identifier) @run @test_name) @_end
  (#set! tag move-test))
