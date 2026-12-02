<?php
namespace Local;

function showVersion($version = PHP_VERSION) {
    echo $version, "\n";
}

\Local\showVersion();
const PHP_VERSION = "shadow";
\Local\showVersion();
