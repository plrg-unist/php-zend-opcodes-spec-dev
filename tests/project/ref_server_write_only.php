<?php
$server = $_SERVER;
$ref =& $server['UNKNOWN_INPUT'];
$server['ZEND_TEST_BIND'] = $ref;
$value = 4;
echo 4, array_key_exists('ZEND_TEST_BIND', $server);
$server['ZEND_TEST_BIND'] =& $value;
echo array_key_exists('ZEND_TEST_BIND', $server), $server['ZEND_TEST_BIND'];

$ref =& $server['OTHER_ZEND_TEST_BIND'];
$ref = 5;
echo $server['OTHER_ZEND_TEST_BIND'];
$ref =& $server['REQUEST_TIME'];
$ref = 8;
echo $server['REQUEST_TIME'];
