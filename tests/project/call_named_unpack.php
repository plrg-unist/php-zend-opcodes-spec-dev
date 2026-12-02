<?php
function receiveOrder($a = 10, $b = 20, $c = 30, ...$rest) {
    echo func_num_args(), ':', $a, ',', $b, ',', $c, '|';
    foreach ($rest as $k => $v) {
        echo $k, '=', $v, ';';
    }
    echo "\n";
}
function changeEntries(&$first, &...$others) {
    $first += 10;
    foreach ($others as &$v) {
        $v += 100;
    }
}
function &arrayReference(&$a) { return $a; }
function typedEntries(int ...$values) {
    foreach ($values as $k => $v) {
        echo $k, '=', $v, ':', gettype($v), ';';
    }
    echo "\n";
}
function typedReferences(int &...$values) {
    foreach ($values as &$slot) { $slot++; }
}
function changeAliasedEntry($before, &$later) {
    $later = 8;
    echo $before[1], ':';
}
function namedOnly(...$rest) {
    $copy = $rest;
    $rest['extra']++;
    echo $copy['extra'], ':', $rest['extra'], "\n";
}
receiveOrder(c: 99);
receiveOrder(...['b' => 2], ...[7, 8, 9]);
receiveOrder(...['extra' => 12], ...[11, 22, 33, 44], tail: 55);
receiveOrder(...['c' => 3], ...['b' => 2], a: 1);
receiveOrder(...[99 => 1, -8 => 2, '01' => 3, '' => 4], rest: 5);
namedOnly(extra: $argc);
$ref = $argc;
$items = [&$ref, 2, 'x' => 3];
$copy = $items;
changeEntries(...$items);
echo $items[0], ':', $items[1], ':', $items['x'], '|', $copy[0], ':', $copy[1], ':', $copy['x'], "\n";
unset($items, $copy);
$isolated = [&$ref, $argc];
unset($ref);
$copy = $isolated;
changeEntries(...$isolated);
echo $isolated[0], ':', $copy[0], ':', $isolated[1], ':', $copy[1], "\n";
changeEntries(...[10, $argc]);
changeEntries(...arrayReference($isolated));
echo $isolated[0], ':', $isolated[1], "\n";
typedEntries('12', ...['21'], fourth: '41');
typedEntries();

$n = '39';
$m = '49';
typedReferences($n, other: $m);
echo $n, ':', $m, '|', strlen(...['string' => 'abc']), "\n";
$cycle = [0, 1];
$cycle[0] = &$cycle;
$previous = $cycle;
changeAliasedEntry(...$cycle);
echo $cycle[1], "\n";
