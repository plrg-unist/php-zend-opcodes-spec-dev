<?php
function readGlobalValue() {
    global $value;
    return $value;
}

function overwriteArgument($argument) {
    $argument = 8;
    return $argument;
}

$value = 1;
$alias = &$value;
echo overwriteArgument(readGlobalValue()), ":", $alias, "\n";
$alias = "abc";
echo strlen($alias), ":", call_user_func("strlen", $alias), ":",
     (int) (readGlobalValue() === $alias), ":", (int) is_string($alias), "\n";
