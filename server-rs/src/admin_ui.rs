//! অ্যাডমিন UI সহায়ক (আগে views/_lib/adminUi.js) — সব হিসাব Rust-এ, page.js শুধু ডাকে।
use serde_json::{json, Value};
const TONES:&[(&str,&str)]=&[("success","ui-badge ui-badge--success"),("danger","ui-badge ui-badge--danger"),("warning","ui-badge ui-badge--warning"),("info","ui-badge ui-badge--info"),("neutral","ui-badge ui-badge--neutral")];
const STATUS_TONE:&[(&str,&str)]=&[("approved","success"),("completed","success"),("active","success"),("success","success"),("healthy","success"),("settled","success"),("won","success"),("win","success"),("verified","success"),("enabled","success"),("running","success"),("connected","success"),("ok","success"),("resolved","success"),("paid","success"),("rejected","danger"),("failed","danger"),("failure","danger"),("error","danger"),("banned","danger"),("blocked","danger"),("critical","danger"),("lost","danger"),("lose","danger"),("loss","danger"),("cancelled","danger"),("canceled","danger"),("disabled","danger"),("stopped","danger"),("down","danger"),("high","danger"),("suspended","danger"),("pending","warning"),("processing","warning"),("warning","warning"),("review","warning"),("pending_review","warning"),("degraded","warning"),("medium","warning"),("setup_required","warning"),("waiting","warning"),("info","info"),("open","info"),("new","info"),("queued","info"),("in_progress","info"),("low","info"),("dismissed","neutral"),("closed","neutral"),("unknown","neutral"),("inactive","neutral"),("void","neutral"),("refunded","neutral")];
const STATUS_LABEL_KEY:&[(&str,&str)]=&[("pending","aui_status_pending"),("approved","aui_status_approved"),("rejected","aui_status_rejected"),("completed","aui_status_completed"),("active","aui_status_active"),("inactive","aui_status_inactive"),("failed","aui_status_failed"),("processing","aui_status_processing"),("cancelled","aui_status_cancelled"),("won","aui_status_won"),("lost","aui_status_lost"),("open","aui_status_open"),("closed","aui_status_closed"),("resolved","aui_status_resolved"),("banned","aui_status_banned"),("verified","aui_status_verified"),("enabled","aui_status_enabled"),("disabled","aui_status_disabled"),("healthy","aui_status_healthy"),("error","aui_status_error"),("running","aui_status_running"),("settled","aui_status_settled")];

fn look<'a>(t:&'a [(&str,&str)],k:&str)->Option<&'a str>{t.iter().find(|x|x.0==k).map(|x|x.1)}
fn s(v:&Value)->String{match v{Value::Null=>String::new(),Value::String(x)=>x.clone(),Value::Bool(b)=>b.to_string(),Value::Number(n)=>n.to_string(),_=>v.to_string()}}
fn num(v:&Value)->f64{match v{Value::Number(n)=>n.as_f64().unwrap_or(f64::NAN),Value::String(x)=>x.trim().parse().unwrap_or(if x.trim().is_empty(){0.0}else{f64::NAN}),Value::Bool(b)=>if *b{1.0}else{0.0},Value::Null=>0.0,_=>f64::NAN}}
pub fn escape_html(v:&Value)->String{s(v).replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;")}
fn tone_for(status:&Value)->&str{look(STATUS_TONE,&s(status).to_lowercase().trim().to_string()).unwrap_or("neutral")}
fn badge_class(status:&Value)->&str{look(TONES,tone_for(status)).unwrap_or(TONES[4].1)}
fn format_number(v:&Value,digits:&Value)->String{
 let v=num(v); if !v.is_finite(){return "0".into()}
 let d=if digits.is_null(){if v.round()==v{0}else{2}}else{num(digits) as usize};
 let raw=format!("{:.*}",d,v.abs());
 let (int,frac)=match raw.split_once('.'){Some((a,b))=>(a.to_string(),format!(".{b}")),None=>(raw,String::new())};
 let mut grouped=String::new();
 for (i,c) in int.chars().enumerate(){ if i>0 && (int.len()-i)%3==0{grouped.push(',')} grouped.push(c) }
 format!("{}{grouped}{frac}",if v<0.0{"-"}else{""})
}
const MINUS:&str="\u{2212}";
fn format_money(amount:&Value,dir:&Value)->String{
 let v=num(amount); let v=if v.is_nan(){0.0}else{v};
 let abs=format_number(&json!(v.abs()),&json!(if v.abs().round()==v.abs(){0}else{2}));
 let sign=match dir.as_str(){Some("in")=>"+",Some("out")=>MINUS,Some("auto")=>if v>0.0{"+"}else if v<0.0{MINUS}else{""},_=>if v<0.0{MINUS}else{""}};
 format!("{sign}\u{09f3}{abs}")
}
fn spark(points:&Value,width:&Value,height:&Value)->Value{
 let w=if num(width)==0.0{120.0}else{num(width)}; let h=if num(height)==0.0{36.0}else{num(height)};
 let vals:Vec<f64>=points.as_array().map(|a|a.iter().map(num).filter(|x|x.is_finite()).collect()).unwrap_or_default();
 if vals.len()<2{return Value::Null}
 let min=vals.iter().cloned().fold(f64::INFINITY,f64::min); let max=vals.iter().cloned().fold(f64::NEG_INFINITY,f64::max);
 let span=if max-min==0.0{1.0}else{max-min}; let pad=2.0; let step=w/(vals.len()-1) as f64;
 let fmt=|x:f64|{let r=(x*100.0).round()/100.0; if r==r.trunc(){format!("{}",r as i64)}else{format!("{r}")}};
 let coords:Vec<String>=vals.iter().enumerate().map(|(i,v)|format!("{}{} {}",if i==0{"M"}else{"L"},fmt(i as f64*step),fmt(pad+(h-pad*2.0)*(1.0-(v-min)/span)))).collect();
 let line=coords.join(" ");
 json!({"line":line,"area":format!("{line} L{} {} L0 {} Z",fmt(w),fmt(h),fmt(h)),"width":w,"height":h,"trend":if vals[vals.len()-1]>=vals[0]{"up"}else{"down"}})
}
/// page.js থেকে JSON ডাক: {"op":..., "args":[...]}
pub fn call(req:&Value)->Value{
 let a=req.get("args").and_then(Value::as_array).cloned().unwrap_or_default();
 let g=|i:usize|a.get(i).cloned().unwrap_or(Value::Null);
 match req.get("op").and_then(Value::as_str).unwrap_or("") {
  "toneFor"=>json!(tone_for(&g(0))),
  "badgeClass"=>json!(badge_class(&g(0))),
  "escapeHtml"=>json!(escape_html(&g(0))),
  "jsonScriptSafe"=>json!(g(0).to_string().replace('<',"\\u003c").replace('>',"\\u003e").replace('&',"\\u0026").replace('\'',"\\u0027").replace('\u{2028}',"\\u2028").replace('\u{2029}',"\\u2029")),
  "statusLabelKey"=>look(STATUS_LABEL_KEY,&s(&g(0)).to_lowercase().trim().to_string()).map_or(Value::Null,|k|json!(k)),
  "statusBadge"=>{let text=if g(1).is_null(){if s(&g(0)).is_empty(){json!("unknown")}else{g(0)}}else{g(1)};
    json!(format!("<span class=\"{}\"><span class=\"ui-badge__dot\" aria-hidden=\"true\"></span><span>{}</span></span>",badge_class(&g(0)),escape_html(&text)))},
  "emptyState"=>json!(format!("<div class=\"ui-empty\"><span class=\"ui-empty__icon\" aria-hidden=\"true\"><i class=\"fas {}\"></i></span>{}<p class=\"ui-empty__text\">{}</p></div>",
    escape_html(&if s(&g(1)).is_empty(){json!("fa-inbox")}else{g(1)}),
    if s(&g(2)).is_empty(){String::new()}else{format!("<p class=\"ui-empty__title\">{}</p>",escape_html(&g(2)))},escape_html(&g(0)))),
  "formatNumber"=>json!(format_number(&g(0),&g(1))),
  "formatMoney"=>json!(format_money(&g(0),&g(1))),
  "moneyHtml"=>{let v=num(&g(0));let v=if v.is_nan(){0.0}else{v};
    let dir=match g(1).as_str(){Some("auto")=>if v>0.0{Some("in")}else if v<0.0{Some("out")}else{None},Some("in")=>Some("in"),Some("out")=>Some("out"),_=>None};
    let cls=format!("ui-money{}{}",match dir{Some("in")=>" ui-money--in",Some("out")=>" ui-money--out",_=>""},if s(&g(2)).is_empty(){String::new()}else{format!(" {}",s(&g(2)))});
    json!(format!("<span class=\"{cls}\">{}</span>",escape_html(&json!(format_money(&json!(v),&g(1))))))},
  "directionFor"=>{let t=s(&g(0)).to_lowercase();
    if ["deposit","win","won","bonus","credit","refund","cashback","commission","referral"].iter().any(|p|t.starts_with(p)){json!("in")}
    else if ["withdraw","bet","debit","loss","lost","fee","charge"].iter().any(|p|t.starts_with(p)){json!("out")}else{Value::Null}},
  "pctDelta"=>{let c=num(&g(0));let p=num(&g(1));let c=if c.is_nan(){0.0}else{c};let p=if p.is_nan(){0.0}else{p};
    if p==0.0{Value::Null}else{json!(((c-p)/p.abs())*100.0)}},
  "sparkPaths"=>spark(&g(0),&g(1),&g(2)),
  // relTime: {ms, now} -> {kind,n} অনুবাদ page.js-এ t দিয়ে
  "relTime"=>{let ms=num(&g(0)); if !ms.is_finite(){return json!("")}
    let sec=((num(&g(1))-ms)/1000.0).round().max(0.0);
    let min=(sec/60.0).round(); let hr=(min/60.0).round(); let day=(hr/24.0).round();
    if sec<45.0{json!({"kind":"just_now"})}else if min<60.0{json!({"kind":"min","n":min})}
    else if hr<24.0{json!({"kind":"hr","n":hr})}else if day<30.0{json!({"kind":"day","n":day})}
    else{json!({"kind":"date","ms":ms})}},
  "isoDay"=>{let t=s(&g(0)); let ok=t.len()>=10 && t.as_bytes()[4]==b'-' && t.as_bytes()[7]==b'-' && t[..10].chars().enumerate().all(|(i,c)|i==4||i==7||c.is_ascii_digit());
    json!(if ok{&t[..10]}else{""})},
  "initials"=>{let t=s(&g(0)); let t=t.trim(); if t.is_empty(){return json!("?")}
    let parts:Vec<&str>=t.split_whitespace().collect();
    let first=parts[0].chars().next().unwrap_or('?');
    let second=if parts.len()>1{parts[parts.len()-1].chars().next().map(|c|c.to_string()).unwrap_or_default()}else{String::new()};
    json!(format!("{first}{second}").to_uppercase())},
  "maskSecret"=>{let t=s(&g(0)); if t.is_empty(){return json!("")}
    let chars:Vec<char>=t.chars().collect();
    json!(format!("\u{2022}\u{2022}\u{2022}\u{2022}{}",if chars.len()>4{chars[chars.len()-4..].iter().collect::<String>()}else{String::new()}))},
  "attrs"=>{let mut out=String::new();
    if let Some(o)=g(0).as_object(){for (k,v) in o{
      if v==&json!(false)||v.is_null(){continue}
      let valid=k.chars().next().is_some_and(|c|c.is_ascii_alphabetic()||c=='_'||c==':') && k.chars().all(|c|c.is_ascii_alphanumeric()||"-_:.".contains(c));
      if !valid||k.to_lowercase().starts_with("on")||k.to_lowercase()=="style"{continue}
      out+=&format!(" {k}"); if v!=&json!(true){out+=&format!("=\"{}\"",escape_html(v))}
    }} json!(out)},
  _=>Value::Null,
 }
}
#[cfg(test)]
mod tests{use super::*;
 fn c(op:&str,args:Value)->Value{call(&json!({"op":op,"args":args}))}
 #[test] fn ui(){
  assert_eq!(c("escapeHtml",json!(["<a>&\"'"])),json!("&lt;a&gt;&amp;&quot;&#39;"));
  assert_eq!(c("toneFor",json!([" Approved "])),json!("success"));
  assert_eq!(c("formatNumber",json!([1234567.891,2])),json!("1,234,567.89"));
  assert_eq!(c("formatMoney",json!([-1500.5,"auto"])),json!("\u{2212}\u{09f3}1,500.50"));
  assert_eq!(c("moneyHtml",json!([100,"in","x"])),json!("<span class=\"ui-money ui-money--in x\">+\u{09f3}100</span>"));
  assert_eq!(c("initials",json!(["mahmud hasan tuhin"])),json!("MT"));
  assert_eq!(c("maskSecret",json!(["abcdef1234"])),json!("\u{2022}\u{2022}\u{2022}\u{2022}1234"));
  assert_eq!(c("attrs",json!([{"class":"a\"b","onclick":"x","hidden":true,"title":null}])),json!(" class=\"a&quot;b\" hidden"));
  assert_eq!(c("sparkPaths",json!([[1,3,2],120,36]))["trend"],json!("up"));
  assert_eq!(c("directionFor",json!(["withdrawal"])),json!("out"));
  assert_eq!(c("pctDelta",json!([150,100])),json!(50.0));
 }
}
