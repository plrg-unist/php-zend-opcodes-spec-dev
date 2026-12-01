<?php
function items($value) { return [$value, 2]; }
function byValue($value) { return $value + 1; }

[&$first, &$second] = items($argc);
$first += 5;
echo $first, ":", $second, "\n";

$value = 7;
$alias =& $value;
$alias =& byValue($argc);
echo $alias, ":", $value, "\n";
items($argc)[0] =& $value;
