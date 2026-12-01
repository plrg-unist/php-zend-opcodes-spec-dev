<?php
$server = $_SERVER;
$value =& $server[PHP_INT_MAX];
unset($value);
$copy = $server;
$copy['forced.key'] = 1;
echo 'A';
$copy[] = 1;
