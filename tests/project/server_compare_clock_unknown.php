<?php
$left = $_SERVER;
$right = $_SERVER;
$left['REQUEST_TIME'] = 7;
$left['PATH'] = 'v';
$right['PATH'] = 'w';
echo 'C', $left <=> $right;
