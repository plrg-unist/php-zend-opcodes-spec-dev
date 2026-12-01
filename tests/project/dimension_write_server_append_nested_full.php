<?php
$copy = $_SERVER;
$copy[PHP_INT_MAX] = 7;
echo $copy[PHP_INT_MAX];
$copy[][] = 7;
echo 7;
