; Vim text objects (tsujp/tree_sitter_noir grammar).
; af / if: function, ac / ic: struct, trait, impl, module or contract, gc: comment.
; "inside" captures skip the braces, as in Zed's Rust queries.

; Functions
(function_item
  body: (_
    "{"
    (_)* @function.inside
    "}")) @function.around

(function_signature_item) @function.around

(lambda
  body: (_) @function.inside) @function.around

; Structs
(struct_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

; Traits
(trait_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

; Impl blocks
(impl_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

; Modules and Aztec contracts
(module_or_contract_item
  body: (_
    "{"
    (_)* @class.inside
    "}")) @class.around

; Comments
(line_comment) @comment.around
(block_comment) @comment.around
(doc_comment) @comment.around
