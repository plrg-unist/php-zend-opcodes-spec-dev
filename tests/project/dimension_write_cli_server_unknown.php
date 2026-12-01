<?php
$copy = $_SERVER;
$copy['argc'] = 9;
echo $copy['argc'], isset($copy['PHP_SPEC_TEST_SERVER_KEY']);
return 9;
