<?php
$server = $_SERVER;
$key =& $server['ZEND_PENDING_KEY'];
echo 'K';
$array = [$key => 1];
