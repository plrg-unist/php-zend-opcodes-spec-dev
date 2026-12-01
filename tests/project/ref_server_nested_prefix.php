<?php
$server = $_SERVER;
$withoutKey = $_SERVER;
unset($withoutKey['MAYBE_P']);
$left = [];
$right = [];
$left[0] =& $left;
$right[0] =& $right;

$a = [$server, $left];
$b = [$withoutKey, $right];
echo 'H', (int) ($a == $b);
