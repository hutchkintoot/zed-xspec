; Scenarios and expectations, by label; imports by href.
(element
  (STag
    (Name) @context
    (Attribute
      (Name) @_attr
      (AttValue) @name))
  (#match? @context "^x:(scenario|expect|pending)$")
  (#eq? @_attr "label")) @item

(element
  (EmptyElemTag
    (Name) @context
    (Attribute
      (Name) @_attr
      (AttValue) @name))
  (#match? @context "^x:(expect|expect-assert|expect-not-assert|expect-report|expect-not-report|expect-valid|expect-rule|like|import)$")
  (#any-of? @_attr "label" "href")) @item
