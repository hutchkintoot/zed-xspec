<?xml version="1.0" encoding="UTF-8"?>
<sch:schema xmlns:sch="http://purl.oclc.org/dsdl/schematron" queryBinding="xslt2">
  <sch:pattern>
    <sch:rule context="order">
      <sch:assert id="has-lines" test="line">An order has at least one line.</sch:assert>
    </sch:rule>
    <sch:rule context="line">
      <sch:assert id="positive-quantity" test="number(@quantity) gt 0">The quantity must be positive.</sch:assert>
    </sch:rule>
  </sch:pattern>
</sch:schema>
