<?php
$amount = $argc;
echo "C";
$_SERVER["PHP_SPEC_TEST_SERVER_KEY"] += $amount;
echo $_SERVER["PHP_SPEC_TEST_SERVER_KEY"];
