<?php
$defaults = ['argc' => -1, 'has.dot' => 'v', 'REQUEST_TIME' => -1];
$joined = $_SERVER + $defaults;
echo $joined['argc'], $joined['has.dot'], (int) isset($joined['REQUEST_TIME']), '|';

$left = $_SERVER;
unset($left['argc']);
$left['keep.dot'] = 8;
$right = $_SERVER;
$right['last.dot'] = 7;
$right['keep.dot'] = 9;
$right['has.dot'] = 5;
$right['gone.dot'] = 1;
unset($right['gone.dot']);

$joined = $left + $right;
echo $joined['argc'], $joined['keep.dot'], $joined['last.dot'], $joined['has.dot'],
     (int) isset($joined['gone.dot']), '|';

$expected = $left;
$expected['argc'] = 1;
$expected['last.dot'] = 7;
$expected['has.dot'] = 5;
echo (int) ($joined === $expected);
$expected = $left;
$expected['argc'] = 1;
$expected['has.dot'] = 5;
$expected['last.dot'] = 7;
echo (int) ($joined === $expected), '|';

$expected = [] + $right;
echo $expected['keep.dot'], $expected['last.dot'], (int) isset($expected['gone.dot']);
$expected = $left + [];
echo (int) isset($expected['argc']), $expected['keep.dot'], '|';

$joined['n.an'] = NAN;
$saved = $joined;
echo (($joined += $joined) === $saved), (int) ($joined === $saved),
     (int) (($joined + []) === $saved), '|';

$expected = $left;
$expected += $defaults;
echo $expected['argc'], $expected['has.dot'], "\n";
