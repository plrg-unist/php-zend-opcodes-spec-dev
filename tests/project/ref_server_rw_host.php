<?php
$server = $_SERVER;
echo "R";
++$server["ZEND_TEST_RW_NUMBER"];
echo $server["ZEND_TEST_RW_NUMBER"];
