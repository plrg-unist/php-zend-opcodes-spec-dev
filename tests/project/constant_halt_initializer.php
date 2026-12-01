<?php
const Offset = __COMPILER_HALT_OFFSET__;
echo (int) (Offset === __COMPILER_HALT_OFFSET__), ":", (int) defined("__COMPILER_HALT_OFFSET__"), "\n";
__halt_compiler();payload
