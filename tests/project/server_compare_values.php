<?php
$left = $_SERVER;
$right = $_SERVER;
$left['argc'] = 2;
echo (int) ($left === $right), (int) ($left == $right), ':',
     $left <=> $right, ':', $right <=> $left, "\n";
$right['argc'] = '2';
echo (int) ($left === $right), (int) ($left == $right), "\n";

$left['argc'] = 1;
$right = $_SERVER;
$left['PHP_SELF'] = $argv[0];
$left['argv'] = $argv;
echo (int) ($left === $right), (int) ($left == $right), "\n";

$shared = [$argc * NAN];
$left['n.'] = $shared;
$right['n.'] = $shared;
echo (int) ($left === $right), (int) ($left == $right), "\n";
$right['n.'] = [$argc * NAN];
echo (int) ($left === $right), (int) ($left == $right), "\n";

$left['n.'] = NAN;
$right = $left;
echo (int) ($left === $right);
$right['argc'] = 1;
echo (int) ($left === $right), ':', $left <=> $right, "\n";
unset($right['argc']);
echo $left <=> $right, ':', $right <=> $left, "\n";
