<?php
function label($first, $last, $labels) {
    return "out $first / {$labels["key:$first/$last/end"]} / $last!";
}

echo label("X", "Y", ["key:X/Y/end" => "ok"]), "\n";
