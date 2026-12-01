<?php
$right = $_SERVER;
unset($right[PHP_INT_MAX]);
$right[PHP_INT_MAX - 1] = 'N';
$joined = [] + $right;
$joined[] = 'N';
echo $joined[PHP_INT_MAX], '|';

unset($right[PHP_INT_MAX - 1]);
$joined = [] + $right;
$joined[] = 'N';
echo $joined[0] ?? '';
