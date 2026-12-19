<?xml version="1.0" encoding="UTF-8"?>
<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
                xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:p="urn:example:prices"
                exclude-result-prefixes="#all" expand-text="yes">

  <!-- The price with VAT added, rounded to cents. -->
  <xsl:function name="p:with-vat" as="xs:decimal">
    <xsl:param name="price" as="xs:decimal"/>
    <xsl:param name="rate" as="xs:decimal"/>
    <xsl:sequence select="round($price * (1 + $rate), 2)"/>
  </xsl:function>

  <!-- Formats an amount as 1 234,50 kr. -->
  <xsl:function name="p:format" as="xs:string">
    <xsl:param name="amount" as="xs:decimal"/>
    <xsl:sequence select="format-number($amount, '# ##0,00', 'sv') || ' kr'"/>
  </xsl:function>

  <xsl:decimal-format name="sv" decimal-separator="," grouping-separator=" "/>

  <xsl:template match="item">
    <li>{p:format(p:with-vat(xs:decimal(@price), 0.25))}</li>
  </xsl:template>

  <xsl:template name="heading">
    <xsl:param name="text" as="xs:string"/>
    <h1>{$text}</h1>
  </xsl:template>

</xsl:stylesheet>
