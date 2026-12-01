<?php
$copy = $_SERVER;
$copy['argc'] = 9;
$copy['PHP_SPEC_TEST_SERVER_KEY'] = 'X';
echo $copy['argc'], $copy['PHP_SPEC_TEST_SERVER_KEY'], $_SERVER['argc'], (bool) $copy;

unset($copy['PHP_SPEC_TEST_SERVER_KEY']);
echo empty($copy['PHP_SPEC_TEST_SERVER_KEY']), (bool) $copy, "\n";
