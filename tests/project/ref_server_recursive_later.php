<?php
$left = $_SERVER;
$right = $_SERVER;
$left['d.x'] = 1;
$right['d.x'] = 2;
$left['c.x'] =& $left;
$right['c.x'] =& $right;
echo (int) ($left === $right), (int) ($left == $right);
