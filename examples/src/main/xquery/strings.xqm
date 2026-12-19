xquery version "3.1";

(:~ String helpers. :)
module namespace s = "urn:example:strings";

(:~ The words of a text, without punctuation. :)
declare function s:words($text as xs:string) as xs:string* {
  tokenize(replace($text, '[\p{P}]', ''), '\s+')[.]
};

(:~ The text with its first letter in upper case. :)
declare function s:capitalize($text as xs:string) as xs:string {
  upper-case(substring($text, 1, 1)) || substring($text, 2)
};
