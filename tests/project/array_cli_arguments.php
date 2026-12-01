<?php
echo $argc, ":", count($argv), ":", is_array($argv), "\n";
echo $argv[0], "\n", __FILE__, "\n";
echo __DIR__, "\n", $_SERVER['argv'][0], "\n";
echo $_SERVER['PHP_SELF'], "\n", $_SERVER['SCRIPT_NAME'], "\n";
echo $_SERVER['SCRIPT_FILENAME'], "\n", $_SERVER['PATH_TRANSLATED'], "\n";
echo $argv[1] ?? "missing", "\n";
