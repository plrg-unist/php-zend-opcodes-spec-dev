<?php
$copy = $_SERVER;
$copy[PHP_INT_MAX - 1] = 1;
echo 'C';
$copy[] += $r;
echo 1;
