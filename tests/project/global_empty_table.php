<?php
echo count($GLOBALS), ':';
unset(
    $GLOBALS['argv'], $GLOBALS['argc'], $GLOBALS['_GET'], $GLOBALS['_POST'],
    $GLOBALS['_COOKIE'], $GLOBALS['_FILES'], $GLOBALS['_SERVER']
);
echo count($GLOBALS), ':';
$GLOBALS['-4'] = 1;
echo $GLOBALS === [-4 => 1], "\n";
