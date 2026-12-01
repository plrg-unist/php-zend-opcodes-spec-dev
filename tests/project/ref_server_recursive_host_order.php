<?php
$left = $_SERVER;
$right = $_SERVER;
$left['argc'] =& $left;
$right['argc'] =& $right;
$left['argv'] = 1;
$right['argv'] = 2;
echo 'B', $left <=> $right;
