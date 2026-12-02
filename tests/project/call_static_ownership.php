<?php
function staticReference() {
    static $cell = 1;
    return [&$cell];
}
$original = staticReference();
$copy = $original;
$copy[0] = 7;
echo $original[0], $copy[0], staticReference()[0], "\n";

function staticArrays($first) {
    static $left = [NAN], $right = [NAN];
    return $first ? $left : $right;
}
$left = staticArrays(true);
echo (int) ($left === staticArrays(true)), (int) ($left === staticArrays(false)), "\n";
