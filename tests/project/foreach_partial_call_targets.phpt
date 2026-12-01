--TEST--
Foreach before a dormant partial with returning and nonreturning call targets
--FILE--
<?php
function stopIteration(): never { exit; }
function unionResult(): Iterator|Countable { throw new Exception; }
function intersectionResult(): Iterator&Countable { throw new Exception; }
function namedResult(): Iterator { throw new Exception; }
function bindThree($first, $second, $third) { return [$first, $second, $third]; }
function bindPrefix($useLiteral, $value) {
    if ($useLiteral) { return bindThree([["first"]], ?, ?); }
    return bindThree($value, ?, ?);
}

$values = [1, 2, 3];
foreach ($values as &$value) { $value += 2; }
unset($value);
foreach ($values as $value) { echo $value; }
if ($argc === 42) {
    $callback = bindPrefix($argc, $values);
    try {
        $callback = bindThree([["first"]], third: ?, second: ?);
    } catch (Throwable $error) {
        echo "caught";
    }
    try {
        $callback = bindThree($values, third: ?, second: ?);
    } finally {
        echo "finally";
    }
    $callback = match ($argc) {
        1 => stopIteration(),
        2 => array_merge(['marker' => true], ?),
        3 => array_sum($values),
        default => exit(9),
    };
}
echo "\n";
--EXPECT--
345
