<?php
$server = $_SERVER;
$value = 2;
$server['argc'] =& $value;
$copy = $server;
$copy['argc'] += 4;
echo $server['argc'], $copy['argc'], $value;

unset($value, $copy['argc']);
$detached = $server;
$detached['argc'] = 7;
echo $server['argc'], $detached['argc'];
$arg =& $detached['argv'][0];
$arg = 'Q';
echo $detached['argv'][0];

$value = 4;
$base = ['v.x' => &$value];
$union = $server + $base;
$value = 5;
echo $union['v.x'];
$fromCopy = [] + $detached;
$fromCopy['argc'] = 2;
echo $detached['argc'], $fromCopy['argc'];

$server['me'] =& $server;
$server['me'] = 'X';
echo $server;
