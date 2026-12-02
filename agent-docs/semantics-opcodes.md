# Opcode assignments for the proposed milestones

Each name in the [pinned opcode syntax](../spec/00-syntax.watsup) has one initial assignment in the [roadmap](semantics-roadmap.md). Introduce the supported operand cases there and extend earlier instructions as later runtime types and behaviors enter. For example, object iteration extends the array foreach rules, and destructors can affect earlier assignment, `FREE` and exception cleanup. The groups cover 212 named opcodes.

## 1. Executable main

```text
NOP ASSIGN PRE_INC IS_SMALLER JMP JMPZ JMPNZ ECHO RETURN
```

## 2. Scalars and control flow

2A covers the scalar cases of these instructions, the string cast, and concatenating compound assignment. It also extends the main-frame instructions from milestone 1.

```text
BOOL BOOL_NOT BOOL_XOR TYPE_CHECK GET_TYPE STRLEN CHECK_VAR QM_ASSIGN COPY_TMP FREE
CAST CONCAT FAST_CONCAT ASSIGN_OP ROPE_INIT ROPE_ADD ROPE_END
```

2B covers the scalar forms of these instructions. It also adds numeric casts, numeric and bitwise `ASSIGN_OP` variants, and the remaining scalar `PRE_INC` cases. The comparison rules serve both standalone results and fused conditional jumps.

```text
ADD SUB MUL DIV MOD SL SR BW_OR BW_AND BW_XOR POW BW_NOT IS_IDENTICAL IS_NOT_IDENTICAL
IS_EQUAL IS_NOT_EQUAL IS_SMALLER_OR_EQUAL SPACESHIP PRE_DEC POST_INC POST_DEC
```

2C adds control flow using the existing conversion and comparison rules.

```text
JMPZ_EX JMPNZ_EX JMP_SET COALESCE JMP_NULL
CASE CASE_STRICT SWITCH_LONG SWITCH_STRING MATCH
```

## 3. Arrays, variables and references

3A introduces by-value construction, element and local reads, and the specialized array builtins. It extends earlier type, truth, comparison, and control-flow opcodes to array operands. Reference-producing forms of the same instructions enter with 3C.

```text
INIT_ARRAY ADD_ARRAY_ELEMENT ADD_ARRAY_UNPACK FETCH_DIM_R FETCH_DIM_IS
ISSET_ISEMPTY_CV ISSET_ISEMPTY_DIM_OBJ COUNT ARRAY_KEY_EXISTS IN_ARRAY
```

3B covers writable elements, ordinary copies, string offsets and by-value destructuring. `ASSIGN_DIM` and `ASSIGN_DIM_OP` take their right-hand operand from the following `OP_DATA`.

```text
ASSIGN_DIM ASSIGN_DIM_OP UNSET_DIM UNSET_CV FETCH_DIM_W FETCH_DIM_RW FETCH_DIM_UNSET FETCH_LIST_R OP_DATA
```

3C introduces explicit references, by-reference destructuring and both modes of `foreach`.

```text
ASSIGN_REF MAKE_REF SEPARATE FETCH_LIST_W FE_RESET_R FE_FETCH_R FE_RESET_RW FE_FETCH_RW FE_FREE
```

3D covers variable names, global bindings and named constants.

```text
FETCH_R FETCH_W FETCH_RW FETCH_IS FETCH_UNSET UNSET_VAR ISSET_ISEMPTY_VAR
BIND_GLOBAL FETCH_GLOBALS DECLARE_CONST FETCH_CONSTANT DEFINED
```

## 4. Calls, closures and standard streams

4A executes `INIT_FCALL` and the literal-name `INIT_FCALL_BY_NAME` for unconditional unit functions and `strlen`. The latter occurs in ordinary recursive calls. Positional by-value sends, read-mode argument fetches, `RECV` and the matching `DO_*` instructions enter here. A checked send can need the target's parameter mode before invocation. A direct call to an unmodeled builtin can evaluate arguments and produce output before stopping at invocation. [Direct calls](../spec/02-vm/24-direct-calls.watsup) · [Argument evaluation](../tests/project/call_unsupported_builtin.php)

4B extends direct calls with named arguments, array unpacking, variadics and by-reference sends and returns. `CHECK_UNDEF_ARGS` fills skipped parameters before invocation. `RECV_INIT` evaluates a deferred default when needed. `VERIFY_RETURN_TYPE` and `VERIFY_NEVER_TYPE` enforce the declared result. `BIND_STATIC` and `BIND_INIT_STATIC_OR_JMP` share a local between calls to the same function. Ordinary and specialized argument-inspection calls see the current positional parameters, including changes made by the callee. [Argument binding](../spec/02-vm/26-call-arguments.watsup) · [Parameter and return checks](../spec/02-vm/27-call-receive.watsup) · [References](../spec/02-vm/28-call-references.watsup) · [Static locals](../spec/02-vm/29-static-locals.watsup) · [Argument inspection](../spec/02-vm/30-argument-inspection.watsup)

```text
SEND_VAR_NO_REF_EX INIT_FCALL_BY_NAME DO_FCALL INIT_FCALL RECV RECV_INIT SEND_VAL
SEND_VAR_EX SEND_REF INIT_NS_FCALL_BY_NAME FETCH_FUNC_ARG FETCH_DIM_FUNC_ARG CHECK_FUNC_ARG
SEND_VAR_NO_REF RETURN_BY_REF SEND_VAL_EX SEND_VAR INIT_USER_CALL SEND_ARRAY SEND_USER
VERIFY_RETURN_TYPE INIT_DYNAMIC_CALL DO_ICALL DO_UCALL DO_FCALL_BY_NAME DECLARE_FUNCTION
DECLARE_LAMBDA_FUNCTION RECV_VARIADIC SEND_UNPACK BIND_LEXICAL BIND_STATIC SEND_FUNC_ARG
FUNC_NUM_ARGS FUNC_GET_ARGS CHECK_UNDEF_ARGS VERIFY_NEVER_TYPE CALLABLE_CONVERT
BIND_INIT_STATIC_OR_JMP FRAMELESS_ICALL_0 FRAMELESS_ICALL_1 FRAMELESS_ICALL_2
FRAMELESS_ICALL_3 JMP_FRAMELESS TYPE_ASSERT ASSERT_CHECK
```

## 5. Objects and class binding

```text
ASSIGN_OBJ ASSIGN_STATIC_PROP ASSIGN_OBJ_OP ASSIGN_STATIC_PROP_OP ASSIGN_OBJ_REF
ASSIGN_STATIC_PROP_REF PRE_INC_STATIC_PROP PRE_DEC_STATIC_PROP POST_INC_STATIC_PROP
POST_DEC_STATIC_PROP NEW UNSET_OBJ FETCH_OBJ_R FETCH_OBJ_W FETCH_OBJ_RW FETCH_OBJ_IS
FETCH_OBJ_FUNC_ARG FETCH_OBJ_UNSET FETCH_CLASS CLONE INIT_METHOD_CALL
INIT_STATIC_METHOD_CALL PRE_INC_OBJ PRE_DEC_OBJ POST_INC_OBJ POST_DEC_OBJ INSTANCEOF
DECLARE_CLASS DECLARE_CLASS_DELAYED DECLARE_ANON_CLASS ISSET_ISEMPTY_PROP_OBJ
FETCH_CLASS_NAME FETCH_STATIC_PROP_R FETCH_STATIC_PROP_W FETCH_STATIC_PROP_RW
FETCH_STATIC_PROP_IS FETCH_STATIC_PROP_FUNC_ARG FETCH_STATIC_PROP_UNSET UNSET_STATIC_PROP
ISSET_ISEMPTY_STATIC_PROP FETCH_CLASS_CONSTANT FETCH_THIS ISSET_ISEMPTY_THIS GET_CLASS
GET_CALLED_CLASS
```

## 6. Exceptions and runtime diagnostics

```text
BEGIN_SILENCE END_SILENCE CATCH THROW HANDLE_EXCEPTION DISCARD_EXCEPTION FAST_CALL FAST_RET
MATCH_ERROR
```

## 7. Advanced declarations and implicit calls

```text
INIT_PARENT_PROPERTY_HOOK_CALL DECLARE_ATTRIBUTED_CONST CALL_TRAMPOLINE
CALLABLE_CONVERT_PARTIAL SEND_PLACEHOLDER
```

## 8. Lifetime and request shutdown

```text
TICKS
```

## 9. Generators and fibers

```text
GENERATOR_CREATE YIELD GENERATOR_RETURN YIELD_FROM
```

## Fixed execution boundary

```text
INCLUDE_OR_EVAL USER_OPCODE EXT_STMT EXT_FCALL_BEGIN EXT_FCALL_END EXT_NOP
```

An executed `INCLUDE_OR_EVAL` crosses the source-loading boundary. `USER_OPCODE` requires a native opcode hook outside the pinned runtime. With no instrumentation callbacks, `EXT_STMT`, `EXT_FCALL_BEGIN` and `EXT_FCALL_END` have no program-visible effect. `EXT_NOP` advances to the next instruction. [Zend handlers](../../php-src/Zend/zend_vm_def.h#L7997)

`OP_DATA` supplies operands to an owning instruction, including some frameless calls. `HANDLE_EXCEPTION` and `CALL_TRAMPOLINE` are engine-created dispatch points whose effects belong to unwinding and magic method calls. `TYPE_ASSERT` checks a builtin argument in compiler-lowered code. `ASSERT_CHECK` controls evaluation of an assertion. Local tick callbacks and fibers can execute PHP code inside the agreed scope. [Argument checks](../../php-src/Zend/zend_vm_def.h#L8959) · [Exception dispatch](../../php-src/Zend/zend_vm_def.h#L8253) · [Magic calls](../../php-src/Zend/zend_vm_def.h#L9092)
