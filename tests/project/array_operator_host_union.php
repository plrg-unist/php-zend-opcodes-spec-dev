<?php
echo ($_SERVER += $_SERVER) === $_SERVER;
echo ($_SERVER + [])['argc'];
echo ([] + $_SERVER)['argc'];
echo ($_SERVER + ['argc' => -1])['argc'];
echo ($_SERVER + $_SERVER)['argc'], '|';
echo count($_SERVER + ['ZOP_UNKNOWN_ENV' => 1]);
