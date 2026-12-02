<?php
function literalValue(): string { return 12; }
function fromCv($v): int { return $v; }
function fromTemporary($v): int { return $v . ".5"; }
function fromReference(&$v): int { return $v; }
function &asReference(&$v): int { return $v; }
function returnArray(): iterable { return [1]; }
echo literalValue(), "|", fromCv("8"), "|", fromTemporary(7), "|", returnArray()[0], "|";
$v = "42";
$alias = &$v;
echo fromReference($v), ":", gettype($v), "|";
asReference($v);
echo gettype($alias), ":", $alias;
