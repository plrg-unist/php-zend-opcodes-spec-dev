<?php
function failWithSecrets(#[SensitiveParameter] ...$tokens) {
    echo $tokens['last'], '|';
    return 1 / (count($tokens) - 2);
}

function forwardLabels($role, ...$labels) {
    $role = 'current';
    $labels['name'] = 'changed';
    return failWithSecrets('secret', last: 'x');
}

function startWithNames(...$incoming) {
    $incoming['only'] = 'changed';
    return forwardLabels('first', 'tail', name: 'original', next: 'second');
}

startWithNames(only: 'initial');
