<?php
function inspectSaved($after, ...$names) {
    return $names['saved'][0] . ':' . $after;
}

function overwriteTable() {
    global $table;
    $table[0] = 2;
    return $table[0];
}

$table = [1];
echo inspectSaved(saved: $table, after: overwriteTable()), ':', $table[0], "\n";
