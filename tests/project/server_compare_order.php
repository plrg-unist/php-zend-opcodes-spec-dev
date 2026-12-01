<?php
$left = $_SERVER;
$right = $_SERVER;
$left['a.'] = 1;
$left['b.'] = 8;
$right['b.'] = 8;
$right['a.'] = 1;
echo (int) ($left === $right), (int) ($left == $right), ':', $left <=> $right, "\n";

$right['a.'] = 4;
$right['b.'] = 3;
echo $left <=> $right, ':', $right <=> $left, "\n";

$left = $_SERVER;
$right = $_SERVER;
$left['a.'] = 2;
$right['b.'] = 2;
echo (int) ($left === $right), (int) ($left == $right), ':',
     $left <=> $right, ':', $right <=> $left, "\n";

$right = $left;
unset($left['argc']);
$left['argc'] = 1;
echo (int) ($left === $right), (int) ($left == $right), ':', $left <=> $right, "\n";
unset($right['argc']);
$right['argc'] = 1;
echo (int) ($left === $right), "\n";
