# Reading an element from a returned reference

`FETCH_DIM_R` reads an element from the value held by its container. When a function returns a reference to an array, the spec follows the reference before reading. For example, suppose `getg()` returns a reference to `[7]` and `take($value)` receives its argument by value. The spec passes `7` for both `take(getg()[0])` and `take(getg()[$key])` when the untyped parameter `$key` holds `0`.

The same rule follows a returned reference to a string. A read at index `0` from a reference to `"qr"` yields `"q"` in the spec. The usual key checks apply to the value reached through the reference.

The pinned PHP 8.6 VM has two routines for the same instruction. Its integer-index routine follows a reference held in a temporary. Its generic routine expects the temporary to contain the array already. On that path Zend warns `Trying to access array offset on array` and passes `null`. The optimizer can select different routines for byte-identical listings. The spec uses a single element-read rule, so execution needs only the container and the key. [Zend generic read](../../php-src/Zend/zend_vm_def.h#L1932) · [Zend integer-index read](../../php-src/Zend/zend_vm_def.h#L10548)

| PHP argument with the default optimizer | Direct Zend | Zend listing replay | Spec |
| --- | --- | --- | --- |
| `getg()[0]` | `7` | Warning, then `null` | `7` |
| `getg()[$key]` with untyped `$key = 0` | Warning, then `null` | Warning, then `null` | `7` |

The fixture prints each argument followed by a newline and spells a null value `null`. The spec writes `7\n7\n` in both profiles. Ordinary Zend and its replay do likewise. Direct optimized Zend writes `7\n` followed by `\nWarning: Trying to access array offset on array in /test.php on line 5\nnull\n`. Optimized replay writes that warning and `null` for both reads, on lines 4 and 5 respectively. All executions have empty stderr and exit status zero. [PHP regression](../tests/project/call_reference_result_dimension.php) · [Test expectations](../tests/semantics.json)
