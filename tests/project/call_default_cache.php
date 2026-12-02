<?php
namespace { const NUMBER = 1.5; const NAME = "hello"; const ITEMS = ["global"]; const FLAG = 1; }
namespace Local {
    function value($a = NUMBER % 2, $name = NAME, $items = ITEMS, $choice = FLAG ? "first" : "second", $x = 0) {
        echo $a, ":", $name, ":", $items[0], ":", $choice, ":", $x, "\n";
    }
    \Local\value();
    const NUMBER = 2.5;
    const NAME = "local";
    const ITEMS = ["local"];
    const FLAG = 0;
    \Local\value(x: 8);
    \Local\value();
}
