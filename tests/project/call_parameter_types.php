<?php
function describe($v) { echo gettype($v), "=", $v, "|"; }
function asInt(int $x) { describe($x); }
function asFloat(float $x) { describe($x); }
function asString(string $x) { describe($x); }
function asBool(bool $x) { describe($x); }
function numericChoice(int|float $x) { describe($x); }
function intOrBool(int|bool $x) { describe($x); }
function userCallable(callable $x) { echo $x, "|"; }
function countIterable(iterable $x) { echo $x[0], "|"; }

asInt("24");
asInt("2.5");
asInt(2.5);
asInt(false);
asFloat(2);
asFloat("3.5");
asString(12);
asString(NAN);
asBool("0");
asBool(NAN);
numericChoice("12");
numericChoice("12.5");
intOrBool("word");
intOrBool(INF);
userCallable("\\AsInT");
userCallable("strlen");
countIterable([7]);
function clockInt(int $value): int { return $value; }
$clock = &$_SERVER["REQUEST_TIME"];
echo gettype(clockInt($clock));
