use crate::EngineError;
use serde::{Deserialize,Deserializer};
use serde_json::{Value,json};
use std::{collections::{BTreeMap,BTreeSet},path::{Path,Component}};
use sha2::{Sha256,Digest};
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {pub version:u32,pub language:String,pub module:String,pub function:String,pub runner:String,pub timeout_seconds:u64,pub policy:Policy,pub rules:Vec<Rule>}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy{pub critical:u8,pub high:u8,pub normal:u8}
#[derive(Debug,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule{pub id:String,pub severity:String,pub before:String,pub after:String,pub args:[i32;3],pub expected:Value,pub approved:bool,pub operator:String}
#[derive(Debug)]
pub struct Validated {pub plan:Plan,pub root:std::path::PathBuf,pub source:String,pub changes:Vec<Change>}
#[derive(Debug)]
pub struct Change {pub id:String,pub rule_id:String,pub start:usize,pub end:usize,pub source:String}
fn invalid(message:impl Into<String>)->EngineError{EngineError::new("INVALID_PLAN",message,2)}
// Deserialize recursively before typed decoding, rejecting duplicate map keys at every depth.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
 fn deserialize<D:Deserializer<'de>>(d:D)->Result<Self,D::Error>{
  struct Visitor;
  impl<'de> serde::de::Visitor<'de> for Visitor {
   type Value=Unique;
   fn expecting(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"JSON without duplicate keys")}
   fn visit_map<M:serde::de::MapAccess<'de>>(self,mut m:M)->Result<Unique,M::Error>{let mut o=serde_json::Map::new();while let Some((k,v))=m.next_entry::<String,Unique>()?{if o.insert(k,v.0).is_some(){return Err(serde::de::Error::custom("duplicate key"))}}Ok(Unique(Value::Object(o)))}
   fn visit_seq<A:serde::de::SeqAccess<'de>>(self,mut a:A)->Result<Unique,A::Error>{let mut v=vec![];while let Some(x)=a.next_element::<Unique>()?{v.push(x.0)}Ok(Unique(Value::Array(v)))}
   fn visit_str<E:serde::de::Error>(self,s:&str)->Result<Unique,E>{Ok(Unique(json!(s)))}
   fn visit_bool<E:serde::de::Error>(self,s:bool)->Result<Unique,E>{Ok(Unique(json!(s)))}
   fn visit_i64<E:serde::de::Error>(self,s:i64)->Result<Unique,E>{Ok(Unique(json!(s)))}
   fn visit_u64<E:serde::de::Error>(self,s:u64)->Result<Unique,E>{Ok(Unique(json!(s)))}
   fn visit_f64<E:serde::de::Error>(self,s:f64)->Result<Unique,E>{Ok(Unique(json!(s)))}
   fn visit_unit<E:serde::de::Error>(self)->Result<Unique,E>{Ok(Unique(Value::Null))}
  } d.deserialize_any(Visitor)
 }
}
pub fn digest(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
pub fn load(path:&Path)->Result<Validated,EngineError>{
 let bytes=std::fs::read(path).map_err(|_|invalid("Cannot read plan"))?;
 let value:Unique=serde_json::from_slice(&bytes).map_err(|e|invalid(e.to_string()))?;
 let plan:Plan=serde_json::from_value(value.0).map_err(|e|invalid(e.to_string()))?;
 if plan.version!=1||plan.timeout_seconds==0||plan.rules.is_empty()||[plan.policy.critical,plan.policy.high,plan.policy.normal].iter().any(|x|*x>100){return Err(invalid("Invalid version, timeout, rules, or policy"))}
 let java=plan.language=="java";
 if !(java&&plan.runner=="maven-junit"&&plan.module.ends_with(".java")||plan.language=="typescript"&&plan.runner=="vitest"&&plan.module.ends_with(".ts")){return Err(invalid("Language, runner, and extension must agree"))}
 let module=Path::new(&plan.module);
 if module.is_absolute()||module.components().any(|c|!matches!(c,Component::Normal(_))){return Err(invalid("Module must be a relative project path"))}
 let root=path.parent().unwrap_or(Path::new(".")).canonicalize().map_err(|_|invalid("Cannot resolve project"))?;
 let target=root.join(module).canonicalize().map_err(|_|invalid("Cannot resolve module"))?;
 if !target.starts_with(&root){return Err(invalid("Module escapes project"))}
 let source=std::fs::read_to_string(target).map_err(|_|invalid("Source must be UTF-8"))?;
 let mut parser=tree_sitter::Parser::new();
 let language=if java{tree_sitter_java::LANGUAGE.into()}else{tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()};
 parser.set_language(&language).map_err(|_|invalid("Parser unavailable"))?;
 let tree=parser.parse(&source,None).ok_or_else(||invalid("Cannot parse source"))?;
 if tree.root_node().has_error(){return Err(invalid("Source has syntax errors"))}
 let name=plan.function.rsplit('.').next().unwrap_or("");
 let mut functions=vec![];
 fn find<'a>(n:tree_sitter::Node<'a>,s:&str,name:&str,out:&mut Vec<tree_sitter::Node<'a>>){if matches!(n.kind(),"method_declaration"|"function_declaration")&&n.child_by_field_name("name").map(|x|&s[x.byte_range()])==Some(name){out.push(n)}let mut c=n.walk();for x in n.named_children(&mut c){find(x,s,name,out)}}
 find(tree.root_node(),&source,name,&mut functions);
 if functions.len()!=1{return Err(invalid("Target must name exactly one function"))}
 let function=functions[0];
 let mut ids=BTreeSet::new();let mut changes=vec![];
 for rule in &plan.rules{
 let idparts:Vec<_>=rule.id.split('-').collect();
 if idparts.len()!=2||idparts[0].is_empty()||!idparts[0].starts_with(|c:char|c.is_ascii_uppercase())||!idparts[0].chars().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit())||idparts[1].is_empty()||!idparts[1].chars().all(|c|c.is_ascii_digit())||!ids.insert(&rule.id){return Err(invalid("Invalid or duplicate rule ID"))}
 if !rule.approved||!matches!(rule.severity.as_str(),"critical"|"high"|"normal")||!(rule.expected=="limit"||rule.expected.as_i64().is_some_and(|v|i32::try_from(v).is_ok())){return Err(invalid("Invalid approval, severity, or expected value"))}
 let mut matches=vec![];
 fn nodes<'a>(n:tree_sitter::Node<'a>,s:&str,r:&Rule,out:&mut Vec<tree_sitter::Node<'a>>){if matches!(n.kind(),"method_declaration"|"function_declaration"|"arrow_function"|"function_expression"|"lambda_expression"|"class_declaration"){return}if ((r.operator=="replace_return"&&n.kind()=="return_statement")||(r.operator!="replace_return"&&n.kind()=="binary_expression"))&&s[n.byte_range()]==r.before{out.push(n)}let mut c=n.walk();for x in n.named_children(&mut c){nodes(x,s,r,out)}}
 let body=function.child_by_field_name("body").ok_or_else(||invalid("Target has no body"))?;nodes(body,&source,rule,&mut matches);
 if matches.len()!=1{return Err(EngineError::new("STALE_TARGET","Change must match exactly one syntax node",2))}
 let n=matches[0];
 let valid=match rule.operator.as_str(){"omit_term"|"boundary"=>{let l=n.child_by_field_name("left");let r=n.child_by_field_name("right");match (l,r){(Some(l),Some(r)) if l.kind()=="identifier"&&r.kind()=="identifier"=>{let a=&source[l.byte_range()];let b=&source[r.byte_range()];let op=source[l.end_byte()..r.start_byte()].trim();if rule.operator=="omit_term"{op=="-"&&rule.after==a}else{matches!(op,">"|"<")&&rule.after.split_whitespace().collect::<String>()==format!("{a}{op}={b}")}},_=>false}},"replace_return"=>{let mut c=n.walk();let names:Vec<_>=n.named_children(&mut c).collect();let replacement=rule.after.strip_prefix("return ").and_then(|s|s.strip_suffix(';'));names.len()==1&&names[0].kind()=="identifier"&&replacement.is_some_and(|s|!s.is_empty()&&s.chars().all(|c|c.is_ascii_alphanumeric()||c=='_')&&source[function.start_byte()..n.start_byte()].contains(s))},_=>false};
 if !valid||rule.before==rule.after{return Err(invalid("Operator restrictions reject change"))}
 let mut changed=source.clone();changed.replace_range(n.byte_range(),&rule.after);
 if parser.parse(&changed,None).is_none_or(|t|t.root_node().has_error()){return Err(invalid("Mutation has syntax errors"))}
 let id=digest(serde_json::to_vec(&json!([plan.module,digest(source.as_bytes()),digest(changed.as_bytes())])).unwrap().as_slice());
 changes.push(Change{id,rule_id:rule.id.clone(),start:n.start_byte(),end:n.end_byte(),source:changed});
 }
 Ok(Validated{plan,root,source,changes})
}
pub fn validate(path:&Path)->Result<Value,EngineError>{let v=load(path)?;let unique:BTreeMap<_,_>=v.changes.iter().map(|c|(&c.id,c)).collect();Ok(json!({"rule_count":v.plan.rules.len(),"mutant_count":unique.len()}))}
