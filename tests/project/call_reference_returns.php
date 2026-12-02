<?php
function valueOf($arg) { return $arg; }
function &variableResult(&$arg) { return $arg; }
function &indirectResult(&$arg) { return variableResult($arg); }
function &valueResult() { return valueOf(8); }
function &expressionResult($arg) { return $arg + 1; }
function &literalResult() { return 3; }
function &assignmentResult() { return ($local = [1]); }
function &missingResult() { return $missing; }

$number = 4;
$copy = indirectResult($number);
$alias = &indirectResult($number);
$alias = 7;
echo $copy, $number, '|';
$bad = &valueResult();
echo $bad, '|';
echo expressionResult($number), '|';
literalResult();
echo assignmentResult()[0], '|';
$empty = &missingResult();
echo (int) ($empty === null), "\n";
