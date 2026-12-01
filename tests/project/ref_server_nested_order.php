<?php
$left = $_SERVER;
$right = $_SERVER;
$left['argc'] =& $left;
$right['argc'] =& $right;
$left['argv'] = 1;
$right['argv'] = 2;

$outerLeft = $_SERVER;
$outerRight = $_SERVER;
$outerLeft['inner.x'] =& $left;
$outerRight['inner.x'] =& $right;
$outerLeft['later.x'] = 1;
$outerRight['later.x'] = 2;
echo 'N', (int) ($outerLeft == $outerRight);
