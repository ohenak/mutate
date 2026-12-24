use crate::EngineError;
use serde::{Deserialize, Deserializer};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub version: u32,
    pub language: String,
    pub module: String,
    pub function: String,
    pub runner: String,
    pub timeout_seconds: u64,
    pub policy: Policy,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub critical: u8,
    pub high: u8,
    pub normal: u8,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub severity: String,
    pub before: String,
    pub after: String,
    pub args: Vec<Value>,
    pub expected: Value,
    pub approved: bool,
    pub operator: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueType {
    Int,
    Long,
    Double,
    Number,
    Boolean,
    String,
}

#[derive(Debug)]
pub struct Validated {
    pub plan: Plan,
    pub root: std::path::PathBuf,
    pub source: String,
    pub changes: Vec<Change>,
    pub param_types: Vec<ValueType>,
    pub return_type: ValueType,
}

#[derive(Debug)]
pub struct Change {
    pub id: String,
    pub rule_id: String,
    pub start: usize,
    pub end: usize,
    pub source: String,
}

fn invalid(message: impl Into<String>) -> EngineError {
    EngineError::new("INVALID_PLAN", message, 2)
}

// Deserialize recursively before typed decoding, rejecting duplicate map keys at every depth.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Unique;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "JSON without duplicate keys")
            }
            fn visit_map<M: serde::de::MapAccess<'de>>(self, mut m: M) -> Result<Unique, M::Error> {
                let mut o = serde_json::Map::new();
                while let Some((k, v)) = m.next_entry::<String, Unique>()? {
                    if o.insert(k, v.0).is_some() {
                        return Err(serde::de::Error::custom("duplicate key"));
                    }
                }
                Ok(Unique(Value::Object(o)))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<Unique, A::Error> {
                let mut v = vec![];
                while let Some(x) = a.next_element::<Unique>()? {
                    v.push(x.0)
                }
                Ok(Unique(Value::Array(v)))
            }
            fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Unique, E> {
                Ok(Unique(json!(s)))
            }
            fn visit_bool<E: serde::de::Error>(self, s: bool) -> Result<Unique, E> {
                Ok(Unique(json!(s)))
            }
            fn visit_i64<E: serde::de::Error>(self, s: i64) -> Result<Unique, E> {
                Ok(Unique(json!(s)))
            }
            fn visit_u64<E: serde::de::Error>(self, s: u64) -> Result<Unique, E> {
                Ok(Unique(json!(s)))
            }
            fn visit_f64<E: serde::de::Error>(self, s: f64) -> Result<Unique, E> {
                Ok(Unique(json!(s)))
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
        }
        d.deserialize_any(Visitor)
    }
}

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn is_valid_rule_id(id: &str) -> bool {
    let parts: Vec<_> = id.split('-').collect();
    parts.len() == 2
        && !parts[0].is_empty()
        && parts[0].starts_with(|c: char| c.is_ascii_uppercase())
        && parts[0]
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && !parts[1].is_empty()
        && parts[1].chars().all(|c| c.is_ascii_digit())
}

fn is_safe_identifier_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !matches!(
            seg,
            "null"
                | "true"
                | "false"
                | "void"
                | "class"
                | "return"
                | "throw"
                | "int"
                | "long"
                | "double"
                | "boolean"
        )
}

pub(crate) fn parse_exception_expected(v: &Value, allow_dotted: bool) -> Option<(&str, &str)> {
    let map = v.as_object()?;
    if map.len() != 2 {
        return None;
    }
    let exc = map.get("exception")?.as_str()?;
    let msg = map.get("message")?.as_str()?;
    if exc.is_empty() || (!allow_dotted && exc.contains('.')) {
        return None;
    }
    if !exc.split('.').all(is_safe_identifier_segment) {
        return None;
    }
    Some((exc, msg))
}

pub(crate) fn value_matches_type(v: &Value, ty: ValueType) -> bool {
    match ty {
        ValueType::Int => v.as_i64().is_some_and(|x| i32::try_from(x).is_ok()),
        ValueType::Long => v.as_i64().is_some(),
        ValueType::Double | ValueType::Number => v.as_f64().is_some_and(f64::is_finite),
        ValueType::Boolean => v.is_boolean(),
        ValueType::String => v.is_string(),
    }
}

fn is_valid_scalar_json(v: &Value) -> bool {
    v.as_i64().is_some()
        || v.as_f64().is_some_and(f64::is_finite)
        || v.is_boolean()
        || v.is_string()
}

fn non_extra_named_children<'a>(n: tree_sitter::Node<'a>) -> Vec<tree_sitter::Node<'a>> {
    let mut c = n.walk();
    n.named_children(&mut c)
        .filter(|child| !child.is_extra())
        .collect()
}

fn non_extra_children<'a>(n: tree_sitter::Node<'a>) -> Vec<tree_sitter::Node<'a>> {
    let mut c = n.walk();
    n.children(&mut c)
        .filter(|child| !child.is_extra())
        .collect()
}

fn parse_java_type(node: tree_sitter::Node, source: &str) -> Option<ValueType> {
    if !matches!(
        node.kind(),
        "integral_type" | "floating_point_type" | "boolean_type" | "type_identifier"
    ) {
        return None;
    }
    match source[node.byte_range()].trim() {
        "int" => Some(ValueType::Int),
        "long" => Some(ValueType::Long),
        "double" => Some(ValueType::Double),
        "boolean" => Some(ValueType::Boolean),
        "String" => Some(ValueType::String),
        _ => None,
    }
}

fn parse_ts_type_annotation(node: tree_sitter::Node, source: &str) -> Option<ValueType> {
    if node.kind() != "type_annotation" {
        return None;
    }
    let children = non_extra_named_children(node);
    if children.len() != 1 || children[0].kind() != "predefined_type" {
        return None;
    }
    match source[children[0].byte_range()].trim() {
        "number" => Some(ValueType::Number),
        "boolean" => Some(ValueType::Boolean),
        "string" => Some(ValueType::String),
        _ => None,
    }
}

fn parse_java_signature(
    tree: &tree_sitter::Tree,
    function: tree_sitter::Node,
    source: &str,
    plan_function: &str,
    name: &str,
) -> Result<(Vec<ValueType>, ValueType, BTreeSet<String>), EngineError> {
    let class_body = function.parent().ok_or_else(|| invalid("Missing class"))?;
    let class = class_body
        .parent()
        .ok_or_else(|| invalid("Missing class"))?;
    if class.kind() != "class_declaration" || class.parent().is_none_or(|p| p.kind() != "program") {
        return Err(invalid("Nested Java target is unsupported"));
    }
    if class.child_by_field_name("type_parameters").is_some() {
        return Err(invalid("Generic Java class is unsupported"));
    }
    let cname = class
        .child_by_field_name("name")
        .map(|n| &source[n.byte_range()])
        .unwrap_or("");
    let mut c = tree.root_node().walk();
    let package = tree
        .root_node()
        .named_children(&mut c)
        .find(|n| n.kind() == "package_declaration")
        .map(|n| {
            source[n.byte_range()]
                .trim()
                .trim_start_matches("package")
                .trim()
                .trim_end_matches(';')
                .to_string()
        });
    let qualified = match package {
        Some(p) => format!("{p}.{cname}.{name}"),
        None => format!("{cname}.{name}"),
    };
    if plan_function != qualified {
        return Err(invalid("Java function does not match package and class"));
    }

    if function.child_by_field_name("type_parameters").is_some()
        || function.child_by_field_name("dimensions").is_some()
    {
        return Err(invalid("Unsupported Java method signature"));
    }
    let modifiers_node = non_extra_named_children(function)
        .into_iter()
        .find(|n| n.kind() == "modifiers")
        .ok_or_else(|| invalid("Java target must be public static"))?;
    let mods: Vec<_> = non_extra_children(modifiers_node)
        .into_iter()
        .map(|m| &source[m.byte_range()])
        .collect();
    if mods != ["public", "static"] {
        return Err(invalid("Java target must be public static"));
    }

    let return_type = function
        .child_by_field_name("type")
        .and_then(|n| parse_java_type(n, source))
        .ok_or_else(|| invalid("Unsupported Java return type"))?;

    let params = function
        .child_by_field_name("parameters")
        .ok_or_else(|| invalid("Missing parameters"))?;
    let mut param_types = vec![];
    let mut allowed = BTreeSet::new();
    for parameter in non_extra_named_children(params) {
        if parameter.kind() != "formal_parameter"
            || parameter.child_by_field_name("dimensions").is_some()
        {
            return Err(invalid("Unsupported Java parameter"));
        }
        for child in non_extra_named_children(parameter) {
            if child.kind() == "modifiers" {
                let pmods: Vec<_> = non_extra_children(child)
                    .into_iter()
                    .map(|m| &source[m.byte_range()])
                    .collect();
                if pmods != ["final"] {
                    return Err(invalid("Unsupported Java parameter modifier"));
                }
            }
        }
        let ptype = parameter
            .child_by_field_name("type")
            .and_then(|n| parse_java_type(n, source))
            .ok_or_else(|| invalid("Unsupported Java parameter type"))?;
        let name_node = parameter
            .child_by_field_name("name")
            .ok_or_else(|| invalid("Unsupported parameter"))?;
        if name_node.kind() != "identifier" {
            return Err(invalid("Parameter must be a name"));
        }
        allowed.insert(source[name_node.byte_range()].to_string());
        param_types.push(ptype);
    }
    Ok((param_types, return_type, allowed))
}

fn parse_ts_signature(
    function: tree_sitter::Node,
    source: &str,
    plan_function: &str,
    name: &str,
) -> Result<(Vec<ValueType>, ValueType, BTreeSet<String>), EngineError> {
    if plan_function != name {
        return Err(invalid("Unsupported TypeScript function name"));
    }
    let export = function
        .parent()
        .ok_or_else(|| invalid("Target must be exported"))?;
    if export.kind() != "export_statement" || export.parent().is_none_or(|p| p.kind() != "program")
    {
        return Err(invalid("Target must be a top-level export"));
    }
    let export_tokens: Vec<_> = non_extra_children(export)
        .into_iter()
        .map(|n| n.kind())
        .collect();
    if export_tokens != ["export", "function_declaration"] {
        return Err(invalid("Unsupported TypeScript export"));
    }
    if function.child_by_field_name("type_parameters").is_some()
        || non_extra_children(function)
            .into_iter()
            .any(|c| matches!(c.kind(), "async" | "*"))
    {
        return Err(invalid("Unsupported TypeScript signature"));
    }
    let return_type = function
        .child_by_field_name("return_type")
        .and_then(|n| parse_ts_type_annotation(n, source))
        .ok_or_else(|| invalid("Unsupported TypeScript return type"))?;

    let params = function
        .child_by_field_name("parameters")
        .ok_or_else(|| invalid("Missing parameters"))?;
    let mut param_types = vec![];
    let mut allowed = BTreeSet::new();
    for parameter in non_extra_named_children(params) {
        if parameter.kind() != "required_parameter"
            || parameter.child_by_field_name("value").is_some()
        {
            return Err(invalid("Unsupported TypeScript parameter"));
        }
        let pattern = parameter
            .child_by_field_name("pattern")
            .ok_or_else(|| invalid("Missing TypeScript parameter name"))?;
        if pattern.kind() != "identifier" {
            return Err(invalid("Parameter must be a name"));
        }
        let ptype_node = parameter
            .child_by_field_name("type")
            .ok_or_else(|| invalid("Missing TypeScript parameter type"))?;
        if non_extra_named_children(parameter).len() != 2 {
            return Err(invalid("Unsupported TypeScript parameter modifier"));
        }
        let ptype = parse_ts_type_annotation(ptype_node, source)
            .ok_or_else(|| invalid("Unsupported TypeScript parameter type"))?;
        allowed.insert(source[pattern.byte_range()].to_string());
        param_types.push(ptype);
    }
    Ok((param_types, return_type, allowed))
}

fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect()
}

fn binary_parts<'a>(
    n: tree_sitter::Node<'a>,
    source: &'a str,
) -> Option<(tree_sitter::Node<'a>, &'a str, tree_sitter::Node<'a>)> {
    if n.kind() != "binary_expression" {
        return None;
    }
    let l = n.child_by_field_name("left")?;
    let r = n.child_by_field_name("right")?;
    let op = source[l.end_byte()..r.start_byte()].trim();
    Some((l, op, r))
}

fn unwrap_parens<'a>(mut n: tree_sitter::Node<'a>) -> tree_sitter::Node<'a> {
    while n.kind() == "parenthesized_expression" {
        let children = non_extra_named_children(n);
        if children.len() != 1 {
            break;
        }
        n = children[0];
    }
    n
}

fn unary_not_operand<'a>(n: tree_sitter::Node<'a>, source: &str) -> Option<tree_sitter::Node<'a>> {
    if n.kind() != "unary_expression" {
        return None;
    }
    let op_node = n
        .child_by_field_name("operator")
        .or_else(|| non_extra_children(n).into_iter().next())?;
    if source[op_node.byte_range()].trim() != "!" {
        return None;
    }
    n.child_by_field_name("operand")
        .or_else(|| n.child_by_field_name("argument"))
}

fn is_numeric_literal_node(n: tree_sitter::Node, source: &str) -> bool {
    let u = unwrap_parens(n);
    if matches!(
        u.kind(),
        "decimal_integer_literal"
            | "hex_integer_literal"
            | "octal_integer_literal"
            | "binary_integer_literal"
            | "decimal_floating_point_literal"
            | "hex_floating_point_literal"
            | "number"
    ) {
        return true;
    }
    if u.kind() == "unary_expression" {
        let op = u
            .child_by_field_name("operator")
            .or_else(|| non_extra_children(u).into_iter().next())
            .map(|o| source[o.byte_range()].trim());
        let inner = u
            .child_by_field_name("operand")
            .or_else(|| u.child_by_field_name("argument"));
        if matches!(op, Some("-" | "+")) {
            return inner.is_some_and(|x| is_numeric_literal_node(x, source));
        }
    }
    false
}

fn is_disallowed_negation_literal(n: tree_sitter::Node, source: &str) -> bool {
    let u = unwrap_parens(n);
    is_numeric_literal_node(u, source)
        || matches!(
            u.kind(),
            "character_literal"
                | "string_literal"
                | "text_block"
                | "null_literal"
                | "string"
                | "template_string"
                | "regex"
                | "null"
                | "undefined"
        )
}

fn make_parser(java: bool) -> Result<tree_sitter::Parser, EngineError> {
    let mut parser = tree_sitter::Parser::new();
    let language: tree_sitter::Language = if java {
        tree_sitter_java::LANGUAGE.into()
    } else {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
    };
    parser
        .set_language(&language)
        .map_err(|_| invalid("Parser unavailable"))?;
    Ok(parser)
}

fn with_wrapped_body<T>(
    wrapped: String,
    java: bool,
    f: impl FnOnce(tree_sitter::Node<'_>, &str) -> Option<T>,
) -> Option<T> {
    let mut parser = make_parser(java).ok()?;
    let tree = parser.parse(&wrapped, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    let root = tree.root_node();
    let fn_node = if java {
        let class_node = non_extra_named_children(root).into_iter().next()?;
        let class_body = class_node.child_by_field_name("body")?;
        non_extra_named_children(class_body).into_iter().next()?
    } else {
        non_extra_named_children(root).into_iter().next()?
    };
    let body = fn_node.child_by_field_name("body")?;
    f(body, &wrapped)
}

fn with_parsed_expr<T>(
    expr: &str,
    java: bool,
    f: impl FnOnce(tree_sitter::Node<'_>, &str) -> Option<T>,
) -> Option<T> {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return None;
    }
    let wrapped = if java {
        format!("class _R {{ static void _m() {{ var _x = ({trimmed}); }} }}")
    } else {
        format!("function _m() {{ const _x = ({trimmed}); }}")
    };
    with_wrapped_body(wrapped, java, |body, code| {
        let stmts = non_extra_named_children(body);
        if stmts.len() != 1 {
            return None;
        }
        let decls: Vec<_> = non_extra_named_children(stmts[0])
            .into_iter()
            .filter(|n| n.kind() == "variable_declarator")
            .collect();
        if decls.len() != 1 {
            return None;
        }
        let val = decls[0].child_by_field_name("value")?;
        if val.kind() != "parenthesized_expression" {
            return None;
        }
        let inner = non_extra_named_children(val);
        if inner.len() != 1 || code[inner[0].byte_range()].trim() != trimmed {
            return None;
        }
        f(inner[0], code)
    })
}

fn with_parsed_return<T>(
    stmt: &str,
    java: bool,
    f: impl FnOnce(tree_sitter::Node<'_>, &str) -> Option<T>,
) -> Option<T> {
    let trimmed = stmt.trim();
    if trimmed.is_empty() {
        return None;
    }
    let wrapped = if java {
        format!("class _R {{ static void _m() {{ {trimmed} }} }}")
    } else {
        format!("function _m() {{ {trimmed} }}")
    };
    with_wrapped_body(wrapped, java, |body, code| {
        let stmts = non_extra_named_children(body);
        if stmts.len() != 1 || stmts[0].kind() != "return_statement" {
            return None;
        }
        if code[stmts[0].byte_range()].trim() != trimmed {
            return None;
        }
        f(stmts[0], code)
    })
}

fn with_expr_any_lang<T>(
    expr: &str,
    java_hint: Option<bool>,
    mut f: impl FnMut(tree_sitter::Node<'_>, &str, bool) -> Option<T>,
) -> Option<T> {
    match java_hint {
        Some(java) => with_parsed_expr(expr, java, |n, s| f(n, s, java)),
        None => with_parsed_expr(expr, true, |n, s| f(n, s, true))
            .or_else(|| with_parsed_expr(expr, false, |n, s| f(n, s, false))),
    }
}

fn with_return_any_lang<T>(
    stmt: &str,
    java_hint: Option<bool>,
    mut f: impl FnMut(tree_sitter::Node<'_>, &str, bool) -> Option<T>,
) -> Option<T> {
    match java_hint {
        Some(java) => with_parsed_return(stmt, java, |n, s| f(n, s, java)),
        None => with_parsed_return(stmt, true, |n, s| f(n, s, true))
            .or_else(|| with_parsed_return(stmt, false, |n, s| f(n, s, false))),
    }
}

fn binary_matches_paired(
    l_src: &str,
    r_src: &str,
    allowed_ops: &[&str],
    after: &str,
    java_hint: Option<bool>,
) -> bool {
    with_expr_any_lang(after, java_hint, |an, asrc, _| {
        let (al, aop, ar) = binary_parts(an, asrc)?;
        if allowed_ops.contains(&aop)
            && norm_ws(l_src) == norm_ws(&asrc[al.byte_range()])
            && norm_ws(r_src) == norm_ws(&asrc[ar.byte_range()])
        {
            Some(())
        } else {
            None
        }
    })
    .is_some()
}

fn literal_matches_type(node: tree_sitter::Node, source: &str, ty: Option<ValueType>) -> bool {
    let text = source[node.byte_range()].trim();
    match ty {
        Some(ValueType::Int) => {
            is_numeric_literal_node(node, source) && text.parse::<i32>().is_ok()
        }
        Some(ValueType::Long) => {
            is_numeric_literal_node(node, source)
                && text
                    .strip_suffix(['L', 'l'])
                    .unwrap_or(text)
                    .parse::<i64>()
                    .is_ok()
        }
        Some(ValueType::Double | ValueType::Number) => {
            is_numeric_literal_node(node, source) && text.parse::<f64>().is_ok_and(f64::is_finite)
        }
        Some(ValueType::Boolean) => matches!(node.kind(), "true" | "false"),
        Some(ValueType::String) => matches!(node.kind(), "string_literal" | "string"),
        None => {
            matches!(node.kind(), "true" | "false" | "string_literal" | "string")
                || (is_numeric_literal_node(node, source)
                    && (text
                        .strip_suffix(['L', 'l'])
                        .unwrap_or(text)
                        .parse::<i64>()
                        .is_ok()
                        || text.parse::<f64>().is_ok_and(f64::is_finite)))
        }
    }
}

fn validate_operator_node(
    operator: &str,
    node: tree_sitter::Node,
    node_src: &str,
    after: &str,
    java_hint: Option<bool>,
    return_type: Option<ValueType>,
    in_scope: Option<&BTreeSet<String>>,
) -> bool {
    match operator {
        "omit_term" => {
            let Some((l, op, r)) = binary_parts(node, node_src) else {
                return false;
            };
            let left = &node_src[l.byte_range()];
            let right = &node_src[r.byte_range()];
            (op == "-" && after == left) || (op == "+" && (after == left || after == right))
        }
        "boundary" => {
            let Some((l, op, r)) = binary_parts(node, node_src) else {
                return false;
            };
            let paired = match op {
                "<" => "<=",
                "<=" => "<",
                ">" => ">=",
                ">=" => ">",
                _ => return false,
            };
            binary_matches_paired(
                &node_src[l.byte_range()],
                &node_src[r.byte_range()],
                &[paired],
                after,
                java_hint,
            )
        }
        "swap_arithmetic" => {
            let Some((l, op, r)) = binary_parts(node, node_src) else {
                return false;
            };
            let allowed: &[&str] = match op {
                "+" => &["-"],
                "-" => &["+"],
                "*" => &["/"],
                "/" => &["*"],
                "%" => &["*", "/"],
                _ => return false,
            };
            binary_matches_paired(
                &node_src[l.byte_range()],
                &node_src[r.byte_range()],
                allowed,
                after,
                java_hint,
            )
        }
        "swap_logical" => {
            let Some((l, op, r)) = binary_parts(node, node_src) else {
                return false;
            };
            let paired = match op {
                "&&" => "||",
                "||" => "&&",
                _ => return false,
            };
            binary_matches_paired(
                &node_src[l.byte_range()],
                &node_src[r.byte_range()],
                &[paired],
                after,
                java_hint,
            )
        }
        "remove_conditional" => after == "true" || after == "false",
        "negate_condition" => {
            if let Some((l, op, r)) = binary_parts(node, node_src) {
                let paired = match op {
                    "==" => Some("!="),
                    "!=" => Some("=="),
                    "===" => Some("!=="),
                    "!==" => Some("==="),
                    ">" => Some("<="),
                    "<=" => Some(">"),
                    "<" => Some(">="),
                    ">=" => Some("<"),
                    _ => None,
                };
                if let Some(p) = paired {
                    if binary_matches_paired(
                        &node_src[l.byte_range()],
                        &node_src[r.byte_range()],
                        &[p],
                        after,
                        java_hint,
                    ) {
                        return true;
                    }
                }
            }
            if node.kind() == "true" {
                return after == "false";
            }
            if node.kind() == "false" {
                return after == "true";
            }
            if let Some(inner) = unary_not_operand(node, node_src) {
                if is_disallowed_negation_literal(inner, node_src) {
                    return false;
                }
                let unwrapped = unwrap_parens(inner);
                return with_expr_any_lang(after, java_hint, |an, asrc, _| {
                    let expected_norm = norm_ws(&node_src[unwrapped.byte_range()]);
                    let actual_norm = norm_ws(&asrc[unwrap_parens(an).byte_range()]);
                    if expected_norm == actual_norm {
                        Some(())
                    } else {
                        None
                    }
                })
                .is_some();
            }
            if is_disallowed_negation_literal(node, node_src) {
                return false;
            }
            let expected_norm = norm_ws(&node_src[unwrap_parens(node).byte_range()]);
            with_expr_any_lang(after, java_hint, |an, asrc, _| {
                let inner = unary_not_operand(an, asrc)?;
                if norm_ws(&asrc[unwrap_parens(inner).byte_range()]) == expected_norm {
                    Some(())
                } else {
                    None
                }
            })
            .is_some()
        }
        "replace_return" => {
            let ret_children = non_extra_named_children(node);
            if ret_children.len() != 1 {
                return false;
            }
            let Some(target) = after
                .strip_prefix("return ")
                .and_then(|s| s.strip_suffix(';'))
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                return false;
            };
            with_return_any_lang(after, java_hint, |ar, asrc, _| {
                let after_children = non_extra_named_children(ar);
                if after_children.len() != 1 {
                    return None;
                }
                let expr = after_children[0];
                if asrc[expr.byte_range()].trim() != target {
                    return None;
                }
                if expr.kind() == "identifier" {
                    if in_scope.is_none_or(|names| names.contains(target)) {
                        return Some(());
                    }
                    return None;
                }
                if literal_matches_type(expr, asrc, return_type) {
                    Some(())
                } else {
                    None
                }
            })
            .is_some()
        }
        _ => false,
    }
}

fn is_non_expression_position(n: tree_sitter::Node) -> bool {
    let Some(parent) = n.parent() else {
        return false;
    };
    let same = |field: &str| parent.child_by_field_name(field) == Some(n);
    match parent.kind() {
        "variable_declarator" => same("name"),
        "formal_parameter"
        | "required_parameter"
        | "optional_parameter"
        | "catch_formal_parameter" => same("name") || same("pattern"),
        "field_access" | "member_expression" => same("field") || same("property"),
        "method_invocation" => same("name"),
        "call_expression" => same("function"),
        "assignment_expression" => same("left"),
        "labeled_statement" | "break_statement" | "continue_statement" | "pair" => {
            same("label") || same("key")
        }
        "update_expression" => true,
        _ => false,
    }
}

fn is_candidate_expression_node(n: tree_sitter::Node) -> bool {
    !n.is_extra()
        && !is_non_expression_position(n)
        && matches!(
            n.kind(),
            "binary_expression"
                | "unary_expression"
                | "parenthesized_expression"
                | "true"
                | "false"
                | "identifier"
                | "field_access"
                | "member_expression"
                | "method_invocation"
                | "call_expression"
                | "decimal_integer_literal"
                | "hex_integer_literal"
                | "octal_integer_literal"
                | "binary_integer_literal"
                | "decimal_floating_point_literal"
                | "hex_floating_point_literal"
                | "character_literal"
                | "string_literal"
                | "text_block"
                | "null_literal"
                | "number"
                | "string"
                | "template_string"
                | "regex"
                | "null"
                | "array_access"
                | "subscript_expression"
                | "ternary_expression"
                | "instanceof_expression"
        )
}

fn collect_in_scope_names(
    return_node: tree_sitter::Node,
    body: tree_sitter::Node,
    source: &str,
    param_names: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut names = param_names.clone();
    let mut blocks = vec![];
    let mut curr = return_node.parent();
    while let Some(node) = curr {
        if matches!(node.kind(), "block" | "statement_block") {
            blocks.push(node);
        }
        if node.id() == body.id() {
            break;
        }
        curr = node.parent();
    }
    for block in blocks {
        for statement in non_extra_named_children(block) {
            if statement.end_byte() > return_node.start_byte() {
                continue;
            }
            if matches!(
                statement.kind(),
                "local_variable_declaration" | "lexical_declaration" | "variable_declaration"
            ) {
                for declaration in non_extra_named_children(statement) {
                    if declaration.kind() == "variable_declarator"
                        && declaration.child_by_field_name("value").is_some()
                    {
                        if let Some(name) = declaration.child_by_field_name("name") {
                            if name.kind() == "identifier" {
                                names.insert(source[name.byte_range()].to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    names
}

/// Validate a standalone rule JSON object for schema, fields, and AST operator shape.
pub fn validate_rule_json(v: &Value) -> Result<(), String> {
    let r: Rule = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
    if !is_valid_rule_id(&r.id) {
        return Err("invalid rule ID".into());
    }
    if !matches!(r.severity.as_str(), "critical" | "high" | "normal") {
        return Err("invalid rule severity".into());
    }
    if r.before.is_empty() || r.after.is_empty() || r.before == r.after {
        return Err("invalid before or after".into());
    }
    if !r.args.iter().all(is_valid_scalar_json) {
        return Err("invalid rule arguments".into());
    }
    let valid_expected = r.expected == "limit"
        || is_valid_scalar_json(&r.expected)
        || parse_exception_expected(&r.expected, true).is_some();
    if !valid_expected {
        return Err("invalid expected value".into());
    }
    let valid = match r.operator.as_str() {
        "replace_return" => with_return_any_lang(&r.before, None, |n, src, java| {
            if validate_operator_node(&r.operator, n, src, &r.after, Some(java), None, None) {
                Some(())
            } else {
                None
            }
        })
        .is_some(),
        "omit_term" | "boundary" | "negate_condition" | "swap_arithmetic" | "swap_logical"
        | "remove_conditional" => with_expr_any_lang(&r.before, None, |n, src, java| {
            if validate_operator_node(&r.operator, n, src, &r.after, Some(java), None, None) {
                Some(())
            } else {
                None
            }
        })
        .is_some(),
        _ => false,
    };
    if !valid {
        return Err("operator shape mismatch".into());
    }
    Ok(())
}

pub fn load(path: &Path) -> Result<Validated, EngineError> {
    let bytes = std::fs::read(path).map_err(|_| invalid("Cannot read plan"))?;
    let value: Unique = serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
    let plan: Plan = serde_json::from_value(value.0).map_err(|e| invalid(e.to_string()))?;
    if plan.version != 1
        || plan.timeout_seconds == 0
        || plan.rules.is_empty()
        || [plan.policy.critical, plan.policy.high, plan.policy.normal]
            .iter()
            .any(|x| *x > 100)
    {
        return Err(invalid("Invalid version, timeout, rules, or policy"));
    }
    let java = plan.language == "java";
    if !(java && plan.runner == "maven-junit" && plan.module.ends_with(".java")
        || plan.language == "typescript" && plan.runner == "vitest" && plan.module.ends_with(".ts"))
    {
        return Err(invalid("Language, runner, and extension must agree"));
    }
    let module = Path::new(&plan.module);
    if module.is_absolute()
        || module
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(invalid("Module must be a relative project path"));
    }
    let root = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(|_| invalid("Cannot resolve project"))?;
    let target = root
        .join(module)
        .canonicalize()
        .map_err(|_| invalid("Cannot resolve module"))?;
    if !target.starts_with(&root) {
        return Err(invalid("Module escapes project"));
    }
    let source = std::fs::read_to_string(target).map_err(|_| invalid("Source must be UTF-8"))?;
    let mut parser = make_parser(java)?;
    let tree = parser
        .parse(&source, None)
        .ok_or_else(|| invalid("Cannot parse source"))?;
    if tree.root_node().has_error() {
        return Err(invalid("Source has syntax errors"));
    }
    let name = plan.function.rsplit('.').next().unwrap_or("");
    let mut functions = vec![];
    fn find<'a>(
        n: tree_sitter::Node<'a>,
        s: &str,
        name: &str,
        out: &mut Vec<tree_sitter::Node<'a>>,
    ) {
        if matches!(n.kind(), "method_declaration" | "function_declaration")
            && n.child_by_field_name("name").map(|x| &s[x.byte_range()]) == Some(name)
        {
            out.push(n)
        }
        let mut c = n.walk();
        for x in n.named_children(&mut c) {
            find(x, s, name, out)
        }
    }
    find(tree.root_node(), &source, name, &mut functions);
    if functions.len() != 1 {
        return Err(invalid("Target must name exactly one function"));
    }
    let function = functions[0];
    let body = function
        .child_by_field_name("body")
        .ok_or_else(|| invalid("Target has no body"))?;
    let (param_types, return_type, allowed) = if java {
        parse_java_signature(&tree, function, &source, &plan.function, name)?
    } else {
        parse_ts_signature(function, &source, &plan.function, name)?
    };

    let mut ids = BTreeSet::new();
    let mut changes = vec![];
    for rule in &plan.rules {
        if !is_valid_rule_id(&rule.id) || !ids.insert(&rule.id) {
            return Err(invalid("Invalid or duplicate rule ID"));
        }
        if !rule.approved || !matches!(rule.severity.as_str(), "critical" | "high" | "normal") {
            return Err(invalid("Invalid approval or severity"));
        }
        if rule.args.len() != param_types.len()
            || !rule
                .args
                .iter()
                .zip(&param_types)
                .all(|(arg, ty)| value_matches_type(arg, *ty))
        {
            return Err(invalid("Rule arguments do not match target signature"));
        }
        let valid_expected = rule.expected == "limit"
            || value_matches_type(&rule.expected, return_type)
            || parse_exception_expected(&rule.expected, java).is_some();
        if !valid_expected {
            return Err(invalid("Invalid expected value for return type"));
        }
        if rule.before.is_empty() || rule.after.is_empty() || rule.before == rule.after {
            return Err(invalid("Invalid before or after"));
        }

        let mut matches = vec![];
        fn nodes<'a>(
            n: tree_sitter::Node<'a>,
            s: &str,
            r: &Rule,
            out: &mut Vec<tree_sitter::Node<'a>>,
        ) {
            if matches!(
                n.kind(),
                "method_declaration"
                    | "function_declaration"
                    | "generator_function_declaration"
                    | "arrow_function"
                    | "function_expression"
                    | "lambda_expression"
                    | "class_declaration"
                    | "class"
            ) {
                return;
            }
            match r.operator.as_str() {
                "replace_return" => {
                    if n.kind() == "return_statement" && s[n.byte_range()] == r.before {
                        out.push(n);
                    }
                }
                "omit_term" | "boundary" | "swap_arithmetic" | "swap_logical" => {
                    if n.kind() == "binary_expression" && s[n.byte_range()] == r.before {
                        out.push(n);
                    }
                }
                "remove_conditional" => {
                    if n.kind() == "if_statement" {
                        if let Some(cond) = n.child_by_field_name("condition") {
                            let inner = unwrap_parens(cond);
                            if s[inner.byte_range()] == r.before {
                                out.push(inner);
                            }
                        }
                    }
                }
                "negate_condition" => {
                    if is_candidate_expression_node(n) && s[n.byte_range()] == r.before {
                        out.push(n);
                    }
                }
                _ => {}
            }
            let mut c = n.walk();
            for x in n.named_children(&mut c) {
                nodes(x, s, r, out);
            }
        }
        nodes(body, &source, rule, &mut matches);
        if matches.len() != 1 {
            return Err(EngineError::new(
                "STALE_TARGET",
                "Change must match exactly one syntax node",
                2,
            ));
        }
        let n = matches[0];
        let scope = if rule.operator == "replace_return" {
            Some(collect_in_scope_names(n, body, &source, &allowed))
        } else {
            None
        };
        if !validate_operator_node(
            &rule.operator,
            n,
            &source,
            &rule.after,
            Some(java),
            Some(return_type),
            scope.as_ref(),
        ) {
            return Err(invalid("Operator restrictions reject change"));
        }

        let mut changed = source.clone();
        changed.replace_range(n.byte_range(), &rule.after);
        if parser
            .parse(&changed, None)
            .is_none_or(|t| t.root_node().has_error())
        {
            return Err(invalid("Mutation has syntax errors"));
        }
        let id = digest(
            serde_json::to_vec(&json!([
                plan.module,
                digest(source.as_bytes()),
                digest(changed.as_bytes())
            ]))
            .unwrap()
            .as_slice(),
        );
        changes.push(Change {
            id,
            rule_id: rule.id.clone(),
            start: n.start_byte(),
            end: n.end_byte(),
            source: changed,
        });
    }
    Ok(Validated {
        plan,
        root,
        source,
        changes,
        param_types,
        return_type,
    })
}

pub fn validate(path: &Path) -> Result<Value, EngineError> {
    let v = load(path)?;
    let unique: BTreeMap<_, _> = v.changes.iter().map(|c| (&c.id, c)).collect();
    Ok(json!({"rule_count":v.plan.rules.len(),"mutant_count":unique.len()}))
}
