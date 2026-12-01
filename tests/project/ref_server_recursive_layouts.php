<?php
$left = $_SERVER;
$right = $_SERVER;
$left['d.x'] = 1;
$right['e.x'] = 1;
$left['c.x'] =& $left;
$right['c.x'] =& $right;
echo (int) ($left === $right);

unset($left, $right);
$left = $_SERVER;
$right = $_SERVER;
unset($left['argc'], $right['argv']);
$left['argc'] = 1;
$right['argv'] = [];
$left['c.x'] =& $left;
$right['c.x'] =& $right;
echo (int) ($left === $right);

unset($left, $right);
$left = $_SERVER;
$right = $_SERVER;
unset($left['argc']);
$left['argc'] = 1;
unset($left['argv'], $right['argv']);
$left['d.x'] = 1;
$right['d.x'] = 2;
$left['c.x'] =& $left;
$right['c.x'] =& $right;
echo (int) ($left === $right), (int) ($right === $left);
