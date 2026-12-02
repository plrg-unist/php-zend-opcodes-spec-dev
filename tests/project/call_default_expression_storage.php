<?php
namespace {
    const SMALL = 4, LARGE = 10, DECIMAL = 4.0, MAYBE = null;
    const PREFIX = "lo", WORD = PREFIX . "ng", FLAGS = ["a", "A", "BC"];
}
namespace Local {
    function casts($small = (string) SMALL, $large = (string) LARGE, $decimal = (string) DECIMAL,
                   $word = (string) WORD, $empty = (array) MAYBE) {
        echo "$small/$large/$decimal/$word/", \count($empty), "\n";
    }
    function strings($left = "" . WORD, $right = WORD . "", $joined = WORD . "!",
                     $single = FLAGS[0] | FLAGS[1], $longer = FLAGS[0] | FLAGS[2],
                     $element = ([WORD] + [])[0]) {
        echo "$left/$right/$joined/$single/$longer/$element\n";
    }

    \Local\casts();
    \Local\strings();
    const SMALL = 8, LARGE = 12, DECIMAL = 5.0, MAYBE = 1;
    const WORD = "new", FLAGS = ["d", "D", "EF"];
    \Local\casts();
    \Local\strings();
}
