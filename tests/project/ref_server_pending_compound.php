<?php
$server = $_SERVER;
$value =& $server['MAYBE_HOST'];
unset($value);
$copy = $server;
$copy['forced.key'] = 1;
echo 1;
$copy['MAYBE_HOST'] += 1;
