<?php
$left = $_SERVER;
$right = $_SERVER;
$left['ZEND_REC'] =& $left;
$right['ZEND_REC'] =& $right;
$left['ZEND_DIFF'] = 1;
$right['ZEND_DIFF'] = 2;
echo 'C', (int) ($left == $right);
