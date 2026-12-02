<?php
function orderValue($x) { echo '<', $x, '>'; return $x; }
function needFixed($one, $two = 2, $three = 3) { echo 'body'; }
function variadicValues(...$extra) { echo 'body'; }
function checkedValues(int ...$extra) { echo 'body'; }
function skippedDefault($one = MISSING_ARGUMENT_DEFAULT, $two = 2) { echo 'body'; }
function referenceValues(&...$extra) { echo 'body'; }
function callableValues(callable ...$extra) { echo 'body'; }
function objectDefault($one = new stdClass, $two = 2) { echo 'body'; }
function traceUntyped(&...$args) {
    unset($GLOBALS['traceArg']);
    $args['k'] = 2;
    return 1 / 0;
}
function traceTyped(int &...$args) {
    unset($GLOBALS['traceArg']);
    $args['k'] = 2;
    return 1 / 0;
}
function runCase($which) {
    echo 'calling|';
    switch ($which) {
    case 'duplicate':
        needFixed(...['one' => 1], one: $missing, two: orderValue(9)); break;
    case 'extra-duplicate':
        variadicValues(...["x\0y" => 1], ...["x\0y" => orderValue(2)]); break;
    case 'named-order':
        variadicValues(...['x' => 4, 0 => 9]); break;
    case 'missing':
        needFixed(...['three' => 3]); break;
    case 'default-error':
        skippedDefault(two: 3); break;
    case 'bad-type':
        checkedValues('9', ...['x' => '4', 'y' => 'bad']); break;
    case 'bad-unpack':
        needFixed(...$missing); break;
    case 'clock-unpack':
        $seconds = &$_SERVER['REQUEST_TIME'];
        needFixed(...$seconds); break;
    case 'untyped-trace':
        $GLOBALS['traceArg'] = 1;
        traceUntyped(k: $GLOBALS['traceArg']); break;
    case 'typed-trace':
        $GLOBALS['traceArg'] = 1;
        traceTyped(k: $GLOBALS['traceArg']); break;
    case 'environment':
        needFixed(...$_ENV); break;
    case 'checked-unknown-name':
        needFixed(unknown: $missing[0]); break;
    case 'checked-unknown-builtin':
        bin2hex(unknown: $missing[0]); break;
    case 'named-unknown-builtin':
        bin2hex(unknown: $which); break;
    case 'extra-reference':
        referenceValues(extra: 7); break;
    case 'deferred-default':
        objectDefault(two: 3); break;
    case 'deferred-callable':
        callableValues('getenv'); break;
    case 'unknown-builtin':
        bin2hex(...[$which]); break;
    default:
        $names = ["x\0y" => 9];
        needFixed(...$names, three: orderValue(3));
    }
}
runCase(defined('CALL_BINDING_CASE') ? CALL_BINDING_CASE : 'unknown');
