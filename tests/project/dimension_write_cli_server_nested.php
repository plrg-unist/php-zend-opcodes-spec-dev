<?php
$copy = $_SERVER;
$copy['argc'] += 2;
echo $copy['argc'];
$originalArgs = $_SERVER['argv'];
$copy['argv'][0] = 'child';
echo $copy['argv'][0], $_SERVER['argv'][0] === $originalArgs[0];

$copy['never.in.env']['n'] = 7;
echo $copy['never.in.env']['n'];
unset($copy['never.in.env']['n']);
echo empty($copy['never.in.env']['n']);
$copy['never.in.env']['n'] = 8;

$snapshot = $copy;
echo $snapshot === $copy;
$copy['argc'] = 9;
echo $snapshot['argc'], $copy['argc'], $_SERVER['argc'],
     $copy['never.in.env']['n'], (bool) $copy, "\n";
