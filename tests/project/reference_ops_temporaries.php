<?php
function valueArray() { return [8]; }
function &localArray() { $local = [1]; return $local; }
function &externalArray(&$array) { return $array; }

$old = 1;
$alias = &$old;
$alias = &valueArray();
echo $alias[0], $old[0], '|';
[&$item] = valueArray();
echo $item, '|';
echo (localArray()[0] = 5), '|';
$live = [7];
externalArray($live)[0] = 6;
echo $live[0], "\n";
