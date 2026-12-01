<?php
$left = $_SERVER;
$left['PATH'] = 'v';
$right = $left;
unset($left['PATH']);
$left['PATH'] = 'v';
echo (int) ($left == $right), 'O', (int) ($left === $right);
