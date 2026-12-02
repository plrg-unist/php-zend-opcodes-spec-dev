use std::collections::{HashMap, HashSet};

use p4spectec::lang::{
    common::prim::num,
    data::{
        intern::CanonId,
        value::flat::{ValueKind, get},
    },
};

use crate::{Arena, Error, Result, Value, ast::fields, case_fields};

mod calls;
mod expressions;

/// Checks the body-relative references of a parsed unit and supported opcode forms before execution.
pub fn validate_unit(arena: &Arena, unit: &Value, opline_size_bytes: i32) -> Result<()> {
    if opline_size_bytes <= 0 {
        return Err(Error::new("opline_size_bytes must be positive"));
    }
    let [filename, _, globals, main, functions, classes] = fields(arena, *unit, "UNIT")?;
    let filename = get::list(arena, &filename)?;
    if filename.is_empty() {
        return Err(Error::new("empty unit filename"));
    }
    for &byte in filename {
        if !(1..=255).contains(&index(arena, byte)?) {
            return Err(Error::new("invalid byte in unit filename"));
        }
    }
    let mut autoglobals = HashSet::new();
    for &global in get::list(arena, &globals)? {
        let name = get::list(arena, &global)?
            .iter()
            .map(|&n| u8::try_from(index(arena, n)?).map_err(|_| Error::new("invalid name byte")))
            .collect::<Result<Vec<_>>>()?;
        if !matches!(name.as_slice(), b"_ENV" | b"_SERVER" | b"_REQUEST")
            || !autoglobals.insert(name)
        {
            return Err(Error::new("unknown or repeated autoglobal"));
        }
    }
    let mut checked = CheckedLiterals::default();
    let classes = get::list(arena, &classes)?;
    let registered = calls::function_table(arena, get::list(arena, &functions)?)?;
    let [main_decl, _, _, _, _, _, _] = fields(arena, main, "BODY")?;
    if get::opt(arena, &fields::<7>(arena, main_decl, "BODYDECL")?[0])?.is_some() {
        return Err(Error::new("main body has a function name"));
    }
    let declarations = calls::Declarations {
        functions: &registered,
        classes,
        scope: None,
    };
    let roots = [(main, None), (functions, None)]
        .into_iter()
        .chain(classes.iter().map(|&class| (class, Some(class))));
    for (root, scope) in roots {
        validate_tree(
            arena,
            root,
            calls::Declarations {
                scope,
                ..declarations
            },
            opline_size_bytes,
            &mut checked,
        )?;
    }
    Ok(())
}

#[derive(Default)]
struct CheckedLiterals {
    shared_arrays: HashMap<u32, CanonId<ValueKind>>,
    constant_literals: HashSet<Value>,
}

fn validate_tree(
    arena: &Arena,
    root: Value,
    declarations: calls::Declarations<'_>,
    opline_size_bytes: i32,
    checked: &mut CheckedLiterals,
) -> Result<()> {
    let mut pending = vec![root];
    while let Some(value) = pending.pop() {
        match arena.value.kind(value.node) {
            ValueKind::Case(_) => match case_fields(arena, value)? {
                ("BODY", &[decl, frame, pool, tries, ranges, children, code]) => {
                    let [temps, cache, locals, statics] = fields(arena, frame, "FRAME")?;
                    let mut static_names = Vec::new();
                    if let Some(table) = get::opt(arena, &statics)? {
                        let [entries, _, _, layout, _] = fields(arena, table, "ARRAY")?;
                        if let Some(layout) = get::opt(arena, &layout)?
                            && let ("MIXED_TABLE", &[_, holes]) = case_fields(arena, layout)?
                            && !get::list(arena, &holes)?.is_empty()
                        {
                            return Err(Error::new("static variable table contains gaps"));
                        }
                        for &entry in get::list(arena, &entries)? {
                            let [key, _] = fields(arena, entry, "ENTRY")?;
                            let ("KEY", &[name]) = case_fields(arena, key)? else {
                                return Err(Error::new("invalid static variable name"));
                            };
                            static_names.push(arena.value.canon_id(name.node));
                        }
                    }
                    let locals = get::list(arena, &locals)?;
                    let mut local_names = HashSet::new();
                    if locals
                        .iter()
                        .any(|name| !local_names.insert(arena.value.canon_id(name.node)))
                    {
                        return Err(Error::new("duplicate compiled variable name"));
                    }
                    let parameters = calls::parameters(arena, decl, locals)?;
                    let cache_size = index(arena, cache)?;
                    if !cache_size.is_multiple_of(8) {
                        return Err(Error::new("unaligned runtime cache size"));
                    }
                    let slots = locals.len() + index(arena, temps)?;
                    // On the pinned 64-bit ABI, offsets use 16-byte zvals after five call-frame slots.
                    if slots > (u32::MAX / 16 - 5) as usize {
                        return Err(Error::new("frame exceeds Zend's slot range"));
                    }
                    let layout = Layout {
                        locals,
                        static_names,
                        slots,
                        cache_size,
                        parameters,
                        pool: get::list(arena, &pool)?,
                    };
                    let code = get::list(arena, &code)?;
                    let [_, _, _, declared_scope, _, _, _] = fields(arena, decl, "BODYDECL")?;
                    let scope = get::opt(arena, &declared_scope)?.and(declarations.scope);
                    layout.validate_code(
                        arena,
                        code,
                        tries,
                        ranges,
                        opline_size_bytes,
                        &calls::Declarations {
                            scope,
                            ..declarations
                        },
                    )?;
                    // Deferred expressions anywhere in declarations or values can contain another body.
                    pending.extend([decl, frame, pool, children]);
                }
                ("BODY", _) => return Err(Error::new("invalid body fields")),
                ("DEFERRED", &[root]) => {
                    expressions::check(
                        arena,
                        root,
                        true,
                        &mut pending,
                        &mut checked.constant_literals,
                    )?;
                }
                (
                    "CLASS",
                    &[
                        header,
                        attrs,
                        backing,
                        interfaces,
                        traits,
                        props,
                        constants,
                        methods,
                    ],
                ) => {
                    pending.extend([header, attrs, interfaces, traits, props, methods]);
                    let backing = get::opt(arena, &backing)?
                        .map(|b| case_fields(arena, b))
                        .transpose()?;
                    for &constant in get::list(arena, &constants)? {
                        if let ("ENUMCASE", &[_, _, _, _, _, root, attrs]) =
                            case_fields(arena, constant)?
                        {
                            let absent = matches!(case_fields(arena, root)?, ("ABSENT", []));
                            if backing.is_none_or(|(kind, _)| (kind == "PURE") != absent) {
                                return Err(Error::new(
                                    "inconsistent enum case backing expression",
                                ));
                            }
                            if !absent {
                                expressions::check(
                                    arena,
                                    root,
                                    false,
                                    &mut pending,
                                    &mut checked.constant_literals,
                                )?;
                            }
                            pending.push(attrs);
                        } else {
                            pending.push(constant);
                        }
                    }
                }
                ("SHARED_ARRAY", &[id, array]) => {
                    let id = u32::try_from(index(arena, id)?)
                        .map_err(|_| Error::new("shared array id exceeds u32"))?;
                    let [entries, _, _, _, _] = fields(arena, array, "ARRAY")?;
                    get::list(arena, &entries)?;
                    let payload = arena.value.canon_id(array.node);
                    match checked.shared_arrays.insert(id, payload) {
                        None => pending.push(array),
                        Some(known) if known == payload => {}
                        Some(_) => {
                            return Err(Error::new(format!("conflicting shared array {id}")));
                        }
                    }
                }
                ("SHARED_ARRAY", _) => return Err(Error::new("invalid shared array fields")),
                ("ARRAY", &[entries, next, cursor, layout, immutable]) => {
                    check_array(
                        arena,
                        entries,
                        next,
                        cursor,
                        layout,
                        get::bool(arena, &immutable)?,
                    )?;
                    pending.push(entries);
                }
                ("ARRAY", _) => return Err(Error::new("invalid array fields")),
                (_, args) => pending.extend_from_slice(args),
            },
            ValueKind::List(items) => {
                if let Some(first) = items.first()
                    && !matches!(arena.value.kind(first.node), ValueKind::Num(_))
                {
                    pending.extend_from_slice(items);
                }
            }
            ValueKind::Opt(Some(child)) => pending.push(*child),
            _ => {}
        }
    }
    Ok(())
}

// A zval inside a constant-expression VALUE cannot itself defer another expression.
fn check_constant_literal(arena: &Arena, value: Value, checked: &mut HashSet<Value>) -> Result<()> {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        if !checked.insert(value) {
            continue;
        }
        match case_fields(arena, value)? {
            ("DEFERRED", _) => {
                return Err(Error::new(
                    "a constant-expression value cannot contain a deferred zval",
                ));
            }
            ("SHARED_ARRAY", &[_, array]) => pending.push(array),
            ("ARRAY", &[entries, _, _, _, _]) => {
                for &entry in get::list(arena, &entries)? {
                    let [_, item] = fields(arena, entry, "ENTRY")?;
                    pending.push(item);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn index(arena: &Arena, value: Value) -> Result<usize> {
    usize::try_from(num::to_int(get::num(arena, &value)?))
        .map_err(|_| Error::new("expected a nonnegative index"))
}

fn signed_index(arena: &Arena, value: Value) -> Result<i64> {
    i64::try_from(num::to_int(get::num(arena, &value)?))
        .map_err(|_| Error::new("expected a signed array index"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operand {
    Unused,
    Immediate(usize),
    Target(usize),
    Literal(usize),
    Cv(usize),
    Tmp(usize),
    Var(usize),
}

impl Operand {
    fn read(arena: &Arena, value: Value, layout: &Layout<'_>) -> Result<Self> {
        let operand = match case_fields(arena, value)? {
            ("UNUSED", []) => Self::Unused,
            ("IMM", &[n]) => Self::Immediate(index(arena, n)?),
            ("TARGET", &[n]) => Self::Target(index(arena, n)?),
            ("LIT", &[n]) => Self::Literal(index(arena, n)?),
            ("CV", &[n]) => Self::Cv(index(arena, n)?),
            ("TMP", &[n]) => Self::Tmp(index(arena, n)?),
            ("VAR", &[n]) => Self::Var(index(arena, n)?),
            _ => return Err(Error::new("invalid operand")),
        };
        match operand {
            Self::Literal(n) if n >= layout.pool.len() => {
                Err(Error::new(format!("missing literal lit[{n}]")))
            }
            Self::Cv(n) if n >= layout.locals.len() => {
                Err(Error::new(format!("invalid local CV{n}")))
            }
            Self::Tmp(n) | Self::Var(n) if !(layout.locals.len()..layout.slots).contains(&n) => {
                Err(Error::new(format!("invalid temporary slot {n}")))
            }
            _ => Ok(operand),
        }
    }

    fn slot(self) -> bool {
        matches!(self, Self::Cv(_) | Self::Tmp(_) | Self::Var(_))
    }

    fn value(self) -> bool {
        self.slot() || matches!(self, Self::Literal(_))
    }

    fn rvalue(self) -> bool {
        matches!(self, Self::Literal(_) | Self::Tmp(_) | Self::Cv(_))
    }

    fn writable(self) -> bool {
        matches!(self, Self::Var(_) | Self::Cv(_))
    }

    fn temporary(self) -> Option<usize> {
        match self {
            Self::Tmp(n) | Self::Var(n) => Some(n),
            _ => None,
        }
    }
}

struct Instruction<'a> {
    name: &'a str,
    result: Operand,
    left: Operand,
    right: Operand,
    smart: Option<&'a str>,
    extended_target: Option<usize>,
    extended_value: usize,
    cache: Option<usize>,
    bound_mask: u32,
}

impl<'a> Instruction<'a> {
    fn uses_jump_table(&self) -> bool {
        matches!(self.name, "SWITCH_LONG" | "SWITCH_STRING" | "MATCH")
    }

    fn uses_dimension_key(&self) -> bool {
        matches!(
            self.name,
            "ASSIGN_DIM"
                | "ASSIGN_DIM_OP"
                | "UNSET_DIM"
                | "FETCH_DIM_R"
                | "FETCH_DIM_W"
                | "FETCH_DIM_RW"
                | "FETCH_DIM_IS"
                | "FETCH_DIM_UNSET"
                | "FETCH_DIM_FUNC_ARG"
                | "FETCH_LIST_R"
                | "FETCH_LIST_W"
                | "ISSET_ISEMPTY_DIM_OBJ"
        )
    }

    fn read(arena: &'a Arena, row: Value, layout: &Layout<'_>) -> Result<Self> {
        let [
            op,
            result,
            left,
            right,
            _,
            ext,
            cache,
            default_cache,
            mask,
            smart,
            numeric,
        ] = fields(arena, row, "OPLINE")?;
        let name = case_fields(arena, op)?.0;
        let result = Operand::read(arena, result, layout)?;
        let left = Operand::read(arena, left, layout)?;
        let right = Operand::read(arena, right, layout)?;
        let smart = get::opt(arena, &smart)?
            .map(|v| case_fields(arena, v))
            .transpose()?
            .map(|(tag, _)| tag);
        let ext = get::opt(arena, &ext)?
            .map(|v| case_fields(arena, v))
            .transpose()?;
        let extended_target = match ext {
            Some(("EXT_TARGET", &[n])) => Some(index(arena, n)?),
            _ => None,
        };
        let extended_value = match ext {
            Some(("EXT_VALUE", &[n])) => index(arena, n)?,
            _ => 0,
        };
        let cache = get::opt(arena, &cache)?
            .map(|n| index(arena, n))
            .transpose()?;
        let bound_mask = match (name, right) {
            ("CALLABLE_CONVERT_PARTIAL", Operand::Immediate(n)) => n,
            ("CALLABLE_CONVERT_PARTIAL", Operand::Literal(_)) => get::opt(arena, &mask)?
                .map(|n| index(arena, n))
                .transpose()?
                .unwrap_or(0),
            _ => 0,
        };
        let row = Self {
            name,
            result,
            left,
            right,
            smart,
            extended_target,
            extended_value,
            cache,
            bound_mask: u32::try_from(bound_mask)
                .map_err(|_| Error::new("bound argument mask exceeds u32"))?,
        };
        let unused = Operand::Unused;
        if result != unused && !result.slot() {
            return Err(Error::new("expected a result slot"));
        }
        let writable = left.writable();
        let optional_key = right.rvalue() || right == unused;
        let valid = match name {
            "NOP" | "CHECK_UNDEF_ARGS" | "VERIFY_NEVER_TYPE" => {
                left == unused && right == unused && result == unused
            }
            "ASSIGN" | "ASSIGN_OP" => writable && right.rvalue(),
            "ASSIGN_REF" => writable && right.writable(),
            "MAKE_REF" => writable && right == unused && result.slot(),
            "SEPARATE" => matches!(left, Operand::Var(_)) && right == unused,
            "ASSIGN_DIM" | "ASSIGN_DIM_OP" => writable && optional_key,
            "UNSET_DIM" => writable && right.rvalue() && result == unused,
            "OP_DATA" => left.value() && right == unused && result == unused,
            "PRE_INC" | "PRE_DEC" => writable && right == unused,
            "POST_INC" | "POST_DEC" => writable && right == unused && result.slot(),
            "ADD"
            | "SUB"
            | "MUL"
            | "MOD"
            | "SL"
            | "SR"
            | "BW_OR"
            | "BW_AND"
            | "BW_XOR"
            | "IS_SMALLER"
            | "IS_SMALLER_OR_EQUAL" => left.value() && right.value() && result.slot(),
            "BW_NOT" => left.value() && right == unused && result.slot(),
            "BOOL" | "BOOL_NOT" | "CAST" | "GET_TYPE" | "STRLEN" | "TYPE_CHECK" | "COUNT" => {
                left.rvalue() && right == unused && result.slot()
            }
            "DIV"
            | "POW"
            | "IS_IDENTICAL"
            | "IS_NOT_IDENTICAL"
            | "IS_EQUAL"
            | "IS_NOT_EQUAL"
            | "SPACESHIP"
            | "BOOL_XOR"
            | "CONCAT"
            | "FAST_CONCAT"
            | "ISSET_ISEMPTY_DIM_OBJ"
            | "ARRAY_KEY_EXISTS" => left.rvalue() && right.rvalue() && result.slot(),
            "INIT_ARRAY" | "ADD_ARRAY_ELEMENT" => {
                (left.value() || (name == "INIT_ARRAY" && left == unused))
                    && (right.rvalue() || right == unused)
                    && result.slot()
            }
            "ADD_ARRAY_UNPACK" => left.value() && right == unused && result.slot(),
            "FETCH_DIM_R" | "FETCH_DIM_IS" | "FETCH_LIST_R" => {
                left.value() && right.rvalue() && result.slot()
            }
            "FETCH_DIM_W" | "FETCH_DIM_RW" => writable && optional_key && result.slot(),
            "FETCH_DIM_UNSET" => writable && right.rvalue() && result.slot(),
            "FETCH_DIM_FUNC_ARG" => left.value() && optional_key && result.slot(),
            "FETCH_LIST_W" => matches!(left, Operand::Var(_)) && right.rvalue() && result.slot(),
            "IN_ARRAY" => left.rvalue() && matches!(right, Operand::Literal(_)) && result.slot(),
            "CHECK_VAR" | "UNSET_CV" => {
                matches!(left, Operand::Cv(_)) && right == unused && result == unused
            }
            "ISSET_ISEMPTY_CV" => {
                matches!(left, Operand::Cv(_)) && right == unused && result.slot()
            }
            "FETCH_R" | "FETCH_W" | "FETCH_RW" | "FETCH_IS" | "FETCH_UNSET"
            | "ISSET_ISEMPTY_VAR" => left.rvalue() && right == unused && result.slot(),
            "FETCH_FUNC_ARG" => left.value() && right == unused && result.slot(),
            "UNSET_VAR" => left.value() && right == unused && result == unused,
            "BIND_GLOBAL" => {
                matches!(left, Operand::Cv(_))
                    && matches!(right, Operand::Literal(_))
                    && result == unused
            }
            "FETCH_GLOBALS" => left == unused && right == unused && result.slot(),
            "DECLARE_CONST" => {
                matches!(left, Operand::Literal(_))
                    && matches!(right, Operand::Literal(_))
                    && result == unused
            }
            "FETCH_CONSTANT" => {
                matches!(left, Operand::Immediate(_))
                    && matches!(right, Operand::Literal(_))
                    && result.slot()
            }
            "DEFINED" => matches!(left, Operand::Literal(_)) && right == unused && result.slot(),
            "QM_ASSIGN" => left.value() && right == unused && result.slot(),
            "COPY_TMP" => {
                matches!(left, Operand::Tmp(_) | Operand::Var(_))
                    && right == unused
                    && result.slot()
            }
            "FE_RESET_R" | "FE_RESET_RW" => {
                (left.rvalue() || (name == "FE_RESET_RW" && matches!(left, Operand::Var(_))))
                    && matches!(right, Operand::Target(_))
                    && result.temporary().is_some()
            }
            "FE_FETCH_R" => left.temporary().is_some() && right.slot(),
            "FE_FETCH_RW" => matches!(left, Operand::Var(_)) && right.slot(),
            "FREE" | "FE_FREE" => {
                let valid_end = if extended_value & 1 != 0 {
                    matches!(right, Operand::Immediate(_))
                } else {
                    right == unused
                };
                left.temporary().is_some() && valid_end && result == unused
            }
            "ROPE_INIT" => left == unused && right.rvalue() && matches!(result, Operand::Tmp(_)),
            "ROPE_ADD" => matches!(left, Operand::Tmp(_)) && right.rvalue() && result == left,
            "ROPE_END" => matches!(left, Operand::Tmp(_)) && right.rvalue() && result.slot(),
            "JMP" => matches!(left, Operand::Target(_)) && right == unused && result == unused,
            "JMPZ" | "JMPNZ" => {
                left.rvalue() && matches!(right, Operand::Target(_)) && result == unused
            }
            "JMPZ_EX" | "JMPNZ_EX" | "JMP_SET" | "COALESCE" | "JMP_NULL" => {
                left.rvalue() && matches!(right, Operand::Target(_)) && result.slot()
            }
            "CASE" | "CASE_STRICT" => {
                matches!(left, Operand::Tmp(_)) && right.rvalue() && result.slot()
            }
            "SWITCH_LONG" | "SWITCH_STRING" | "MATCH" => {
                left.value() && matches!(right, Operand::Literal(_)) && result == unused
            }
            "ECHO" | "RETURN" => left.rvalue() && right == unused && result == unused,
            "RETURN_BY_REF" => left.value() && right == unused && result == unused,
            "VERIFY_RETURN_TYPE" => {
                layout.parameters.returns
                    && (left.value() || left == unused)
                    && right == unused
                    && (!matches!(left, Operand::Literal(_)) || result.slot())
            }
            "BIND_STATIC" | "BIND_INIT_STATIC_OR_JMP" => {
                matches!(left, Operand::Cv(_))
                    && result == unused
                    && if name == "BIND_STATIC" {
                        right.value() || right == unused
                    } else {
                        matches!(right, Operand::Target(_))
                    }
            }
            "FUNC_NUM_ARGS" => left == unused && right == unused && result.slot(),
            "FUNC_GET_ARGS" => {
                matches!(left, Operand::Unused | Operand::Literal(_))
                    && right == unused
                    && result.slot()
            }
            "INIT_FCALL" | "INIT_FCALL_BY_NAME" | "INIT_NS_FCALL_BY_NAME" => {
                (if name == "INIT_FCALL" {
                    matches!(left, Operand::Immediate(_))
                } else {
                    left == unused
                }) && matches!(right, Operand::Literal(_))
                    && result == unused
            }
            "DO_ICALL" | "DO_UCALL" | "DO_FCALL" | "DO_FCALL_BY_NAME" => {
                left == unused && right == unused
            }
            "RECV" | "RECV_INIT" | "RECV_VARIADIC" => {
                matches!(left, Operand::Immediate(_))
                    && match name {
                        "RECV" => right == unused || matches!(right, Operand::Immediate(_)),
                        "RECV_INIT" => matches!(right, Operand::Literal(_)),
                        _ => right == unused,
                    }
                    && matches!(result, Operand::Cv(_))
            }
            "SEND_VAL" | "SEND_VAL_EX" | "SEND_VAR" | "SEND_VAR_EX" | "SEND_REF"
            | "SEND_VAR_NO_REF" | "SEND_VAR_NO_REF_EX" | "SEND_FUNC_ARG" | "CHECK_FUNC_ARG" => {
                (match name {
                    "SEND_VAL" | "SEND_VAL_EX" => matches!(
                        left,
                        Operand::Literal(_) | Operand::Tmp(_) | Operand::Var(_)
                    ),
                    "SEND_VAR" | "SEND_VAR_EX" | "SEND_REF" => left.writable(),
                    "CHECK_FUNC_ARG" => left == unused,
                    _ => matches!(left, Operand::Var(_)),
                }) && matches!(right, Operand::Immediate(_) | Operand::Literal(_))
                    && result == unused
            }
            "SEND_USER" | "SEND_UNPACK" => {
                left.value() && matches!(right, Operand::Immediate(_)) && result == unused
            }
            _ => return Ok(row),
        };
        if !valid {
            return Err(Error::new(format!("wrong operands for {name}")));
        }
        let names = match (name, left, right) {
            (
                "FETCH_R" | "FETCH_W" | "FETCH_RW" | "FETCH_IS" | "FETCH_UNSET" | "FETCH_FUNC_ARG"
                | "ISSET_ISEMPTY_VAR" | "UNSET_VAR" | "DECLARE_CONST" | "DEFINED",
                Operand::Literal(n),
                _,
            )
            | ("BIND_GLOBAL", _, Operand::Literal(n)) => n..n + 1,
            (
                "INIT_FCALL" | "SEND_VAL" | "SEND_VAL_EX" | "SEND_VAR" | "SEND_VAR_EX" | "SEND_REF"
                | "SEND_VAR_NO_REF" | "SEND_VAR_NO_REF_EX" | "SEND_FUNC_ARG" | "CHECK_FUNC_ARG",
                _,
                Operand::Literal(n),
            ) => n..n + 1,
            ("INIT_FCALL_BY_NAME", _, Operand::Literal(n)) => n..n + 2,
            ("INIT_NS_FCALL_BY_NAME", _, Operand::Literal(n)) => n..n + 3,
            ("FETCH_CONSTANT", Operand::Immediate(flags), Operand::Literal(n)) => {
                n..n + if flags & 2048 != 0 { 3 } else { 2 }
            }
            _ => 0..0,
        };
        for n in names {
            if layout.literal_tag(arena, n)? != "STRING" {
                return Err(Error::new(format!(
                    "expected a name string in lit[{n}] for {name}"
                )));
            }
        }
        if matches!(name, "DEFINED" | "FETCH_CONSTANT" | "BIND_GLOBAL")
            && (!extended_value.is_multiple_of(8) || extended_value >= layout.cache_size)
        {
            return Err(Error::new(format!("invalid runtime cache slot for {name}")));
        }
        if name == "CONCAT" && matches!((left, right), (Operand::Literal(_), Operand::Literal(_))) {
            return Err(Error::new("CONCAT has no two-literal handler"));
        }
        for operand in [left, right] {
            if let Operand::Literal(n) = operand {
                if name == "OP_DATA" {
                    // Its owner's operand contract also accepts an attribute table for DECLARE_ATTRIBUTED_CONST.
                    continue;
                }
                let ("LITERAL", &[value]) = case_fields(arena, layout.pool[n])? else {
                    return Err(Error::new(format!(
                        "expected a value in lit[{n}] for {name}"
                    )));
                };
                if matches!(
                    name,
                    "CONCAT" | "FAST_CONCAT" | "ROPE_INIT" | "ROPE_ADD" | "ROPE_END"
                ) && !matches!(case_fields(arena, value)?.0, "STRING" | "REFCOUNTED_STRING")
                {
                    return Err(Error::new(format!(
                        "expected a string in lit[{n}] for {name}"
                    )));
                }
            }
        }
        let valid_ext = if row.uses_jump_table() || matches!(name, "FE_FETCH_R" | "FE_FETCH_RW") {
            extended_target.is_some()
        } else {
            matches!(ext, None | Some(("EXT_VALUE", [_])))
        };
        let cache_bytes = match name {
            "INIT_FCALL" | "INIT_FCALL_BY_NAME" | "INIT_NS_FCALL_BY_NAME" => 8,
            "SEND_VAL" | "SEND_VAL_EX" | "SEND_VAR" | "SEND_VAR_EX" | "SEND_REF"
            | "SEND_VAR_NO_REF" | "SEND_VAR_NO_REF_EX" | "SEND_FUNC_ARG" | "CHECK_FUNC_ARG"
                if matches!(right, Operand::Literal(_)) =>
            {
                16
            }
            _ => 0,
        };
        if cache.is_some() != (cache_bytes != 0)
            || cache.is_some_and(|n| !layout.cache_fits(n, cache_bytes))
        {
            return Err(Error::new(format!("invalid runtime cache slot for {name}")));
        }
        let default_cache = get::opt(arena, &default_cache)?
            .map(|n| index(arena, n))
            .transpose()?;
        let deferred_default = matches!((name, right), ("RECV_INIT", Operand::Literal(n))
            if layout.literal_tag(arena, n)? == "DEFERRED");
        if default_cache.is_some() != deferred_default
            || default_cache.is_some_and(|n| !layout.cache_fits(n, 16))
        {
            return Err(Error::new(format!("invalid default cache slot for {name}")));
        }
        if !valid_ext || get::opt(arena, &mask)?.is_some() {
            return Err(Error::new(format!("unexpected metadata for {name}")));
        }
        if get::bool(arena, &numeric)? {
            let Operand::Literal(n) = right else {
                return Err(Error::new(
                    "numeric-string-key requires a dimension literal",
                ));
            };
            if !row.uses_dimension_key()
                || layout.literal_tag(arena, n)? != "INT"
                || layout.literal_tag(arena, n + 1)? != "STRING"
            {
                return Err(Error::new("invalid numeric-string-key literal pair"));
            }
        }
        if row.uses_dimension_key()
            && name != "UNSET_DIM"
            && let Operand::Literal(n) = right
            && layout.literal_tag(arena, n)? == "UNDEF"
        {
            return Err(Error::new(
                "undef dimension key must be a compiled variable",
            ));
        }
        if let ("IN_ARRAY", Operand::Literal(n)) = (name, right) {
            let [value] = fields(arena, layout.pool[n], "LITERAL")?;
            let array = match case_fields(arena, value)? {
                ("SHARED_ARRAY", &[_, array]) => array,
                _ => value,
            };
            let [entries, _, _, _, _] = fields(arena, array, "ARRAY")?;
            if extended_value == 0 {
                for &entry in get::list(arena, &entries)? {
                    let [key, _] = fields(arena, entry, "ENTRY")?;
                    if case_fields(arena, key)?.0 != "KEY" {
                        return Err(Error::new("non-strict IN_ARRAY requires string keys"));
                    }
                }
            }
        }
        match (name, result, left) {
            ("BIND_STATIC" | "BIND_INIT_STATIC_OR_JMP", _, Operand::Cv(n)) => {
                // On the pinned ABI a static table bucket is 32 bytes. BIND_STATIC packs bind flags in its offset.
                let offset = if name == "BIND_STATIC" {
                    extended_value & !7
                } else {
                    extended_value
                };
                if !offset.is_multiple_of(32)
                    || layout.static_names.get(offset / 32)
                        != Some(&arena.value.canon_id(layout.locals[n].node))
                {
                    return Err(Error::new(
                        "static variable offset does not identify the named binding",
                    ));
                }
            }
            ("FUNC_GET_ARGS", _, Operand::Literal(n)) => {
                let [value] = fields(arena, layout.pool[n], "LITERAL")?;
                let valid = matches!(case_fields(arena, value)?, ("INT", &[n]) if signed_index(arena, n)? >= 0);
                if !valid {
                    return Err(Error::new("argument offset must be a nonnegative integer"));
                }
            }
            ("INIT_ARRAY" | "ADD_ARRAY_ELEMENT" | "CAST", _, Operand::Literal(n))
                if (name != "CAST" || extended_value == 7)
                    && layout.literal_tag(arena, n)? == "UNDEF" =>
            {
                return Err(Error::new("undef cannot be an array element"));
            }
            ("JMP_NULL", _, _) if extended_value & 3 == 3 => {
                return Err(Error::new("invalid nullsafe chain mode"));
            }
            ("CAST", _, _) if !(4..=8).contains(&extended_value) => {
                return Err(Error::new("invalid cast type"));
            }
            ("ASSIGN_OP" | "ASSIGN_DIM_OP", _, _) if !(1..=12).contains(&extended_value) => {
                return Err(Error::new("unknown compound assignment operator"));
            }
            ("FETCH_DIM_W" | "FETCH_DIM_RW" | "FETCH_DIM_UNSET" | "FETCH_DIM_FUNC_ARG", _, _)
                if extended_value > 4 =>
            {
                return Err(Error::new("unknown dimension fetch mode"));
            }
            ("FETCH_DIM_R" | "FETCH_LIST_R" | "FETCH_DIM_FUNC_ARG", _, Operand::Literal(n))
                if layout.literal_tag(arena, n)? == "UNDEF" =>
            {
                return Err(Error::new(
                    "undef dimension source must be a compiled variable",
                ));
            }
            // The pinned ABI stores two zend_string pointers per temporary zval slot.
            ("ROPE_INIT", Operand::Tmp(base), _)
                if extended_value == 0 || extended_value.div_ceil(2) > layout.slots - base =>
            {
                return Err(Error::new("invalid rope storage"));
            }
            ("ROPE_ADD" | "ROPE_END", _, Operand::Tmp(base))
                if extended_value / 2 >= layout.slots - base =>
            {
                return Err(Error::new("invalid rope storage"));
            }
            ("ROPE_END", Operand::Tmp(dst) | Operand::Var(dst), Operand::Tmp(base))
                if dst >= base && dst - base <= extended_value / 2 =>
            {
                return Err(Error::new("rope result overlaps its storage"));
            }
            _ => {}
        }
        Ok(row)
    }
}

struct Layout<'a> {
    locals: &'a [Value],
    static_names: Vec<CanonId<ValueKind>>,
    slots: usize,
    cache_size: usize,
    parameters: calls::Parameters,
    pool: &'a [Value],
}

impl Layout<'_> {
    fn cache_fits(&self, offset: usize, bytes: usize) -> bool {
        offset.is_multiple_of(8) && offset <= self.cache_size && bytes <= self.cache_size - offset
    }

    fn literal_tag<'a>(&self, arena: &'a Arena, n: usize) -> Result<&'a str> {
        let literal = self
            .pool
            .get(n)
            .ok_or_else(|| Error::new(format!("missing literal lit[{n}]")))?;
        let [value] = fields(arena, *literal, "LITERAL")?;
        Ok(match case_fields(arena, value)?.0 {
            "REFCOUNTED_STRING" => "STRING",
            tag => tag,
        })
    }

    fn validate_ranges(
        &self,
        arena: &Arena,
        tries: Value,
        ranges: Value,
        code: &[Instruction<'_>],
        executable: usize,
    ) -> Result<()> {
        let mut previous = 0;
        for &region in get::list(arena, &tries)? {
            let [start, catch, finally, end] = fields(arena, region, "TRY")?;
            let (start, catch, finally, end) = (
                index(arena, start)?,
                index(arena, catch)?,
                index(arena, finally)?,
                index(arena, end)?,
            );
            if [start, catch, finally, end]
                .into_iter()
                .any(|n| n >= code.len())
                || catch >= executable
                || finally >= executable
                || code[catch].name == "OP_DATA"
                || code[finally].name == "OP_DATA"
                || start < previous
                || (catch != 0 && catch < start)
                || (finally != 0 && finally < start.max(catch))
                || (finally == 0) != (end == 0)
                || end < finally
            {
                return Err(Error::new("invalid try region"));
            }
            previous = start;
        }
        previous = 0;
        for &range in get::list(arena, &ranges)? {
            let [slot, kind, start, end] = fields(arena, range, "LIVE")?;
            let (start, end) = (index(arena, start)?, index(arena, end)?);
            if !(self.locals.len()..self.slots).contains(&index(arena, slot)?)
                || index(arena, kind)? > 4
                || start < previous
                || start >= end
                || end > code.len()
            {
                return Err(Error::new("invalid live range"));
            }
            previous = start;
        }
        Ok(())
    }

    fn validate_data(&self, arena: &Arena, owner: &str, operand: Operand) -> Result<()> {
        let valid = match owner {
            "ASSIGN_DIM" | "ASSIGN_OBJ" | "ASSIGN_STATIC_PROP" => operand.rvalue(),
            "ASSIGN_OBJ_REF" | "ASSIGN_STATIC_PROP_REF" => {
                matches!(operand, Operand::Var(_) | Operand::Cv(_))
            }
            "DECLARE_ATTRIBUTED_CONST" => matches!(operand, Operand::Literal(_)),
            _ => operand.value(),
        };
        if !valid {
            return Err(Error::new(format!("wrong OP_DATA operand for {owner}")));
        }
        if let Operand::Literal(n) = operand {
            if owner == "DECLARE_ATTRIBUTED_CONST" {
                fields::<1>(arena, self.pool[n], "ATTRIBUTES")?;
            } else {
                let tag = self.literal_tag(arena, n)?;
                if matches!(owner, "ASSIGN_DIM" | "ASSIGN_DIM_OP") && tag == "UNDEF" {
                    return Err(Error::new("undef cannot be a dimension assignment value"));
                }
            }
        }
        Ok(())
    }

    fn validate_code(
        &self,
        arena: &Arena,
        rows: &[Value],
        tries: Value,
        ranges: Value,
        opline_size_bytes: i32,
        declarations: &calls::Declarations<'_>,
    ) -> Result<()> {
        let code: Vec<_> = rows
            .iter()
            .map(|&row| Instruction::read(arena, row, self))
            .collect::<Result<_>>()?;
        // Nested switches can leave several unreachable cleanup instructions after a return.
        let mut executable = code.as_slice();
        while let Some((last, before)) = executable.split_last()
            && last.name == "FREE"
            && last.extended_value == 2
        {
            executable = before;
        }
        let Some(last) = executable.last() else {
            return Err(Error::new("body has no instructions"));
        };
        self.parameters.check_receives(&code, executable.len())?;
        if !matches!(
            last.name,
            "RETURN"
                | "RETURN_BY_REF"
                | "GENERATOR_RETURN"
                | "THROW"
                | "FAST_RET"
                | "JMP"
                | "MATCH"
                | "MATCH_ERROR"
                | "VERIFY_NEVER_TYPE"
        ) && !(executable.len() == code.len() && matches!(last.name, "DO_ICALL" | "DO_UCALL"))
        {
            return Err(Error::new("body can fall past its final instruction"));
        }
        let mut needs_data = false;
        let mut tables = HashSet::new();
        let mut name_cache_slots = HashMap::new();
        for (i, op) in code.iter().enumerate() {
            let name_cache = match op.name {
                "BIND_GLOBAL" => Some((op.extended_value, "global binding")),
                "FETCH_CONSTANT" | "DEFINED" => Some((op.extended_value, "constant lookup")),
                "INIT_FCALL" | "INIT_FCALL_BY_NAME" | "INIT_NS_FCALL_BY_NAME" => {
                    op.cache.map(|slot| (slot, "function lookup"))
                }
                _ => None,
            };
            if let Some((slot, kind)) = name_cache
                && name_cache_slots
                    .insert(slot, kind)
                    .is_some_and(|prior| prior != kind)
            {
                return Err(Error::new("incompatible runtime cache slot kinds"));
            }
            if (op.name == "OP_DATA") != needs_data {
                return Err(Error::new(format!("unpaired OP_DATA at instruction {i}")));
            }
            if needs_data {
                self.validate_data(arena, code[i - 1].name, op.left)?;
            }
            needs_data = matches!(
                op.name,
                "ASSIGN_DIM"
                    | "ASSIGN_DIM_OP"
                    | "ASSIGN_OBJ"
                    | "ASSIGN_OBJ_OP"
                    | "ASSIGN_OBJ_REF"
                    | "ASSIGN_STATIC_PROP"
                    | "ASSIGN_STATIC_PROP_OP"
                    | "ASSIGN_STATIC_PROP_REF"
                    | "DECLARE_ATTRIBUTED_CONST"
                    | "FRAMELESS_ICALL_3"
            );
            for operand in [op.left, op.right] {
                if let Operand::Target(target) = operand {
                    check_target(executable, target)?;
                }
            }
            if let Some(target) = op.extended_target {
                check_target(executable, target)?;
            }
            if op.name == "FE_FREE"
                && let Operand::Immediate(distance) = op.right
                && !code[i..].get(distance).is_some_and(|end| {
                    end.name == "FE_FREE"
                        && end.left.temporary() == op.left.temporary()
                        && (distance == 0 || end.extended_value & 1 == 0)
                })
            {
                return Err(Error::new("invalid foreach cleanup offset"));
            }
            if let Some(smart) = op.smart {
                let jump = match smart {
                    "SMART_JMPZ" => "JMPZ",
                    "SMART_JMPNZ" => "JMPNZ",
                    _ => return Err(Error::new("unknown smart branch")),
                };
                if !smart_producer(op.name)
                    || !matches!(op.result, Operand::Tmp(_))
                    || !code
                        .get(i + 1)
                        .is_some_and(|next| next.name == jump && next.left == op.result)
                {
                    return Err(Error::new(format!(
                        "mismatched smart branch at instruction {i}"
                    )));
                }
            }
            if op.uses_jump_table() {
                let Operand::Literal(n) = op.right else {
                    return Err(Error::new("expected jump-table literal"));
                };
                if !tables.insert(n) {
                    return Err(Error::new("shared jump-table literal"));
                }
                check_jump_table(
                    arena,
                    self.pool[n],
                    op.name,
                    executable,
                    i,
                    opline_size_bytes,
                )?;
            }
        }
        self.validate_ranges(arena, tries, ranges, &code, executable.len())?;
        calls::check(arena, self.pool, &code, tries, declarations)
    }
}

fn check_array(
    arena: &Arena,
    entries: Value,
    next: Value,
    cursor: Value,
    layout: Value,
    immutable: bool,
) -> Result<()> {
    let entries = get::list(arena, &entries)?;
    let (capacity, packed) = match get::opt(arena, &layout)?
        .map(|v| case_fields(arena, v))
        .transpose()?
    {
        None | Some(("MIXED_LITERAL", [])) => (None, false),
        Some(("PACKED_LITERAL", &[n])) => (Some(array_capacity(arena, n, "packed")?), true),
        Some(("MIXED_TABLE", &[n, holes])) => {
            let capacity = array_capacity(arena, n, "mixed")?;
            let holes = get::list(arena, &holes)?;
            let used = entries.len() + holes.len();
            if used > capacity {
                return Err(Error::new("invalid mixed array holes"));
            }
            let mut previous = None;
            for &hole in holes {
                let position = index(arena, hole)?;
                if position >= used || previous.is_some_and(|p| p >= position) {
                    return Err(Error::new("invalid mixed array holes"));
                }
                previous = Some(position);
            }
            (Some(capacity), false)
        }
        _ => return Err(Error::new("invalid array literal layout")),
    };
    if let Some(cursor) = get::opt(arena, &cursor)? {
        match case_fields(arena, cursor)? {
            ("ORDINAL_CURSOR", &[n]) => {
                if index(arena, n)? > entries.len() {
                    return Err(Error::new("array cursor exceeds entry count"));
                }
            }
            ("PHYSICAL_CURSOR", &[n]) => {
                let position = index(arena, n)?;
                if capacity.is_none_or(|capacity| position > capacity) {
                    return Err(Error::new("invalid physical array cursor"));
                }
            }
            _ => return Err(Error::new("invalid array cursor")),
        }
    }
    let mut keys = HashSet::new();
    let mut next_index = i64::MIN;
    for &entry in entries {
        let [key, value] = fields(arena, entry, "ENTRY")?;
        match case_fields(arena, key)? {
            ("INDEX", &[n]) => {
                let n = signed_index(arena, n)?;
                if packed && (n < 0 || n < next_index || capacity.is_some_and(|c| n >= c as i64)) {
                    return Err(Error::new("invalid key for packed array layout"));
                }
                next_index = next_index.max(n.saturating_add(1));
            }
            ("KEY", [_]) if packed => {
                return Err(Error::new("invalid key for packed array layout"));
            }
            ("KEY", [_]) => {}
            _ => return Err(Error::new("invalid array key")),
        }
        if !keys.insert(arena.value.canon_id(key.node)) {
            return Err(Error::new("duplicate array key"));
        }
        let payload = match case_fields(arena, value)? {
            ("SHARED_ARRAY", &[_, array]) => array,
            _ => value,
        };
        match case_fields(arena, payload)? {
            ("UNDEF", _) => return Err(Error::new("undef cannot be an array element")),
            ("REFCOUNTED_STRING", _) if immutable => {
                return Err(Error::new(
                    "an immutable array cannot contain a refcounted string",
                ));
            }
            ("ARRAY", &[_, _, _, _, child_immutable])
                if immutable && !get::bool(arena, &child_immutable)? =>
            {
                return Err(Error::new(
                    "an immutable array cannot contain a mutable array",
                ));
            }
            _ => {}
        }
    }
    if let Some(next) = get::opt(arena, &next)?
        && signed_index(arena, next)? < next_index
    {
        return Err(Error::new(
            "next array index precedes an existing integer key",
        ));
    }
    Ok(())
}

fn array_capacity(arena: &Arena, value: Value, kind: &str) -> Result<usize> {
    let capacity = index(arena, value)?;
    // HT_MIN_SIZE and HT_MAX_SIZE on the pinned 64-bit Zend build.
    if !(8..=1 << 30).contains(&capacity) || !capacity.is_power_of_two() {
        return Err(Error::new(format!("invalid {kind} array capacity")));
    }
    Ok(capacity)
}

fn check_jump_table(
    arena: &Arena,
    literal: Value,
    name: &str,
    code: &[Instruction<'_>],
    dispatch: usize,
    opline_size_bytes: i32,
) -> Result<()> {
    let [array] = fields(arena, literal, "LITERAL")?;
    let [entries, _, _, _, _] = fields(arena, array, "ARRAY")?;
    for &entry in get::list(arena, &entries)? {
        let [key, target] = fields(arena, entry, "ENTRY")?;
        let kind = case_fields(arena, key)?.0;
        if (name == "SWITCH_STRING" && kind != "KEY") || (name == "SWITCH_LONG" && kind != "INDEX")
        {
            return Err(Error::new(format!("invalid jump-table key for {name}")));
        }
        let [target] = fields(arena, target, "INT")?;
        let target = index(arena, target)?;
        check_target(code, target)?;
        check_jump_displacement(name, dispatch, target, opline_size_bytes)?;
    }
    Ok(())
}

fn check_jump_displacement(
    name: &str,
    dispatch: usize,
    target: usize,
    opline_size_bytes: i32,
) -> Result<()> {
    let displacement = (target as i128 - dispatch as i128) * i128::from(opline_size_bytes);
    if i32::try_from(displacement).is_err() {
        return Err(Error::new(format!(
            "{name} at instruction {dispatch} has a jump-table displacement of {displacement} bytes to @{target}, outside the signed 32-bit range"
        )));
    }
    Ok(())
}

fn check_target(code: &[Instruction<'_>], target: usize) -> Result<()> {
    if code.get(target).is_some_and(|op| op.name != "OP_DATA") {
        Ok(())
    } else {
        Err(Error::new(format!("invalid jump target @{target}")))
    }
}

fn smart_producer(name: &str) -> bool {
    matches!(
        name,
        "IS_IDENTICAL"
            | "IS_NOT_IDENTICAL"
            | "IS_EQUAL"
            | "IS_NOT_EQUAL"
            | "IS_SMALLER"
            | "IS_SMALLER_OR_EQUAL"
            | "CASE"
            | "CASE_STRICT"
            | "ISSET_ISEMPTY_CV"
            | "ISSET_ISEMPTY_VAR"
            | "ISSET_ISEMPTY_DIM_OBJ"
            | "ISSET_ISEMPTY_PROP_OBJ"
            | "ISSET_ISEMPTY_STATIC_PROP"
            | "INSTANCEOF"
            | "TYPE_CHECK"
            | "DEFINED"
            | "IN_ARRAY"
            | "ARRAY_KEY_EXISTS"
    )
}

#[cfg(test)]
mod tests {
    use super::check_jump_displacement;

    #[test]
    fn jump_table_displacements_include_both_signed_limits() {
        check_jump_displacement("MATCH", 2, 0, 1 << 30).unwrap(); // INT32_MIN
        check_jump_displacement("MATCH", 0, 1, i32::MAX).unwrap();
        check_jump_displacement("MATCH", 1, 1, i32::MAX).unwrap();

        for (dispatch, target, size, displacement) in [
            (3, 0, 715_827_883, -2_147_483_649_i64),
            (0, 2, 1 << 30, 2_147_483_648),
        ] {
            let error = check_jump_displacement("MATCH", dispatch, target, size).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!(
                    "MATCH at instruction {dispatch} has a jump-table displacement of {displacement} bytes to @{target}, outside the signed 32-bit range"
                )
            );
        }
    }
}
