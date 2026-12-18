; Run buttons for Zed tasks (tsujp/tree_sitter_noir grammar).
; Each match shows a run button on the @run node. The @run text is passed to tasks
; as $ZED_CUSTOM_run, and tasks opt in with "tags". See docs/configuration.md.

; #[test], #[test(should_fail)] and #[test(should_fail_with = "...")] functions,
; at the top level or inside modules and contracts. Attributes are siblings of the
; function in this grammar, so the attribute must come right before the function.
(
  (attribute_item
    (content) @_attribute)
  .
  (function_item
    name: (identifier) @run)
  (#match? @_attribute "^test(\\(|$)")
  (#set! tag noir-test)
)

; fn main() at the top level of a file (binary packages).
(
  (source_file
    (function_item
      name: (identifier) @run))
  (#eq? @run "main")
  (#set! tag noir-main)
)
