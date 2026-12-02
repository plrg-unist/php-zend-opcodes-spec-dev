<?php
function callBeforeDeclaration($name) {
    $items = [];
    updateBoth($items[], $$name);
    echo $items[0], $local, '|';
    updateBoth(second: $items['a']['b'], first: $$name);
    echo $items['a']['b'], $local, '|';
    updateBoth($left, $right);
    echo $left, $right, '|';
    updateBoth(first: answer(), second: forwardResult());
    echo forwardResult(), '|';
}
function answer() { return 5; }
function &forwardResult() { global $shared; return $shared; }
function updateBoth(&$first, &$second) {
    $first = 2;
    $second = 3;
}
function updateOne(&$arg) { ++$arg; echo $arg, '|'; }

$shared = 1;
callBeforeDeclaration('local');
updateOne(answer());
updateOne(forwardResult());
call_user_func('updateOne', $shared);
call_user_func('updateOne', $missing);
echo $shared, "\n";
