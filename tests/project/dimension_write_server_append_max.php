<?php
$copy = $_SERVER;
$copy[PHP_INT_MAX] = 1;
unset($copy[PHP_INT_MAX]);
echo ($copy[] += 7), $copy[PHP_INT_MAX];

unset($copy[PHP_INT_MAX]);
$copy[][] = 7;
echo $copy[PHP_INT_MAX][0];

unset($copy[PHP_INT_MAX]);
$copy[] = 'X';
echo $copy[PHP_INT_MAX];
$copy[] = $r;
echo 'X';
