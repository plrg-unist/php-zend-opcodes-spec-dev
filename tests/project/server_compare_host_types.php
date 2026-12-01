<?php
$left = $_SERVER;
$right = $_SERVER;
$empty = [];
$left['REQUEST_TIME'] = $empty;
$left['REQUEST_TIME_FLOAT'] = $empty;
echo (int) ($left === $right), (int) ($right === $left), ':',
     $left <=> $right, ':', $right <=> $left, "\n";

$left['PATH'] = $empty;
$left['argc'] = 2;
echo (int) ($left === $right), (int) ($left == $right), "\n";

$left = $_SERVER;
$left['PATH'] = 'v';
$right['PATH'] = 'v';
echo (int) ($left === $right), (int) ($left == $right), ':', $left <=> $right, "\n";
unset($left['PATH'], $right['PATH']);
echo (int) ($left === $right), "\n";
