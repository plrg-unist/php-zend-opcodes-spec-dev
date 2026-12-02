<?php
declare(strict_types=1);

function outOfRange($position) {
    return func_get_arg($position);
}

$mode = defined('CALL_TEST_MODE') ? CALL_TEST_MODE : "global-num";
switch ($mode) {
    case "global-num": func_num_args(); break;
    case "global-list": func_get_args(); break;
    case "global-index": func_get_arg(0); break;
    case "negative": func_get_arg(-1); break;
    case "past-end": outOfRange(1); break;
    case "strict": func_get_arg(true); break;
    case "missing": func_get_arg(); break;
    case "surplus": func_get_args(1); break;
    case "host":
        $position = &$_SERVER['REQUEST_TIME'];
        echo "position|";
        func_get_arg($position);
        break;
}
