<?php
$left = $_SERVER;
$right = $_SERVER;
$left['c.x'] =& $left;
$right['c.x'] =& $right;
$left['d.x'] = 1;
$right['d.x'] = 2;
echo 'E', $left === $right;
