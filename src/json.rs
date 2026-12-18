
// Minimal JSON parser (objects/arrays/strings/numbers/bools/null), stdlib only.
#[derive(Debug, Clone)]
pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
impl Value {
    pub fn get(&self, k: &str) -> Option<&Value> {
        if let Value::Obj(m) = self { m.iter().find(|(key, _)| key == k).map(|(_, v)| v) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_num(&self) -> Option<f64> { if let Value::Num(x) = self { Some(*x) } else { None } }
    pub fn as_bool(&self) -> Option<bool> { if let Value::Bool(b) = self { Some(*b) } else { None } }
    pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
}
pub fn parse(s: &str) -> Result<Value, String> {
    let b: Vec<char> = s.chars().collect(); let mut i = 0usize;
    let v = value(&b, &mut i)?; ws(&b, &mut i);
    if i != b.len() { return Err("trailing characters in JSON".into()); }
    Ok(v)
}
fn ws(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
fn value(b: &[char], i: &mut usize) -> Result<Value, String> {
    ws(b, i); if *i >= b.len() { return Err("unexpected end of JSON".into()); }
    match b[*i] {
        '{' => { *i += 1; let mut m = Vec::new(); ws(b, i);
            if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Value::Obj(m)); }
            loop { let k = match value(b, i)? { Value::Str(s) => s, _ => return Err("object key must be string".into()) };
                ws(b, i); if *i >= b.len() || b[*i] != ':' { return Err("expected ':'".into()); } *i += 1;
                let v = value(b, i)?; m.push((k, v)); ws(b, i);
                match b.get(*i) { Some(',') => *i += 1, Some('}') => { *i += 1; break; } _ => return Err("expected ',' or '}'".into()) } }
            Ok(Value::Obj(m)) }
        '[' => { *i += 1; let mut a = Vec::new(); ws(b, i);
            if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Value::Arr(a)); }
            loop { a.push(value(b, i)?); ws(b, i);
                match b.get(*i) { Some(',') => *i += 1, Some(']') => { *i += 1; break; } _ => return Err("expected ',' or ']'".into()) } }
            Ok(Value::Arr(a)) }
        '"' => { *i += 1; let mut s = String::new();
            while *i < b.len() && b[*i] != '"' {
                if b[*i] == '\\' { *i += 1; match b.get(*i) { Some('n') => s.push('\n'), Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'), Some(c) => s.push(*c), None => return Err("bad escape".into()) } }
                else { s.push(b[*i]); } *i += 1; }
            if *i >= b.len() { return Err("unterminated string".into()); } *i += 1; Ok(Value::Str(s)) }
        't' => lit(b, i, "true", Value::Bool(true)),
        'f' => lit(b, i, "false", Value::Bool(false)),
        'n' => lit(b, i, "null", Value::Null),
        _ => { let start = *i;
            while *i < b.len() && (b[*i].is_ascii_digit() || "-+.eE".contains(b[*i])) { *i += 1; }
            let txt: String = b[start..*i].iter().collect();
            txt.parse::<f64>().map(Value::Num).map_err(|_| format!("bad number {txt}")) }
    }
}
fn lit(b: &[char], i: &mut usize, word: &str, v: Value) -> Result<Value, String> {
    for c in word.chars() { if b.get(*i) != Some(&c) { return Err(format!("bad literal, expected {word}")); } *i += 1; }
    Ok(v)
}
pub fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n") }
