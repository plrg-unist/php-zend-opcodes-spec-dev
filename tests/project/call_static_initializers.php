<?php
$value = "old";
$old =& $value;
static $value = ["main"];
echo $old, ":", $GLOBALS["value"][0], "\n";

function recursiveSeed($depth) {
    static $value = $depth ? recursiveSeed($depth - 1) + 100 : 4;
    echo $value, "/";
    return ++$value;
}
echo recursiveSeed(2), "\n";
echo recursiveSeed(9), "\n";

function rememberFirst($input) {
    static $value = $input;
    echo $value ?? "null", "/";
    $value = $input;
    unset($value);
}
rememberFirst(null);
rememberFirst(9);
rememberFirst(20);
echo "\n";
