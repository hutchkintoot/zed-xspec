; A ▶ in the gutter next to x:description runs the file, and next to each x:scenario runs that scenario.
(
  (element
    (STag
      (Name) @run
      (#match? @run "^[A-Za-z_][A-Za-z0-9_.-]*:description$")))
  (#set! tag xspec-file)
)

(
  (element
    (STag
      (Name) @run
      (#match? @run "^[A-Za-z_][A-Za-z0-9_.-]*:scenario$")))
  (#set! tag xspec-scenario)
)
