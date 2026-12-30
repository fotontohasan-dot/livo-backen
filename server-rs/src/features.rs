//! ফিচার রেজিস্ট্রি (আগে views/_lib/featureRegistry.js) — একমাত্র সত্যের উৎস।
use serde_json::{json, Map, Value};

pub struct Feature { pub key:&'static str, pub label:&'static str, pub label_key:&'static str, pub description_key:&'static str, pub category:&'static str, pub icon:&'static str, pub order:i64 }
pub const FEATURES:&[Feature]=&[
 Feature{key:"games",label:"Casino Games",label_key:"admin_ff_name_games",description_key:"admin_ff_desc_games",category:"gaming",icon:"fa-dice",order:10},
 Feature{key:"provider_wallet",label:"Provider Wallet API",label_key:"admin_ff_name_provider_wallet",description_key:"admin_ff_desc_provider_wallet",category:"gaming",icon:"fa-right-left",order:11},
 Feature{key:"tickets",label:"Event Tickets",label_key:"admin_ff_name_tickets",description_key:"admin_ff_desc_tickets",category:"gaming",icon:"fa-ticket",order:12},
 Feature{key:"sports",label:"Sports",label_key:"admin_ff_name_sports",description_key:"admin_ff_desc_sports",category:"sports",icon:"fa-futbol",order:20},
 Feature{key:"sports_betting",label:"Sports Betting",label_key:"admin_ff_name_sports_betting",description_key:"admin_ff_desc_sports_betting",category:"sports",icon:"fa-ticket",order:21},
 Feature{key:"accumulator",label:"Accumulator",label_key:"admin_ff_name_accumulator",description_key:"admin_ff_desc_accumulator",category:"sports",icon:"fa-layer-group",order:22},
 Feature{key:"tournaments",label:"Tournaments",label_key:"admin_ff_name_tournaments",description_key:"admin_ff_desc_tournaments",category:"sports",icon:"fa-trophy",order:23},
 Feature{key:"deposit",label:"Deposit",label_key:"admin_ff_name_deposit",description_key:"admin_ff_desc_deposit",category:"wallet",icon:"fa-arrow-down",order:30},
 Feature{key:"withdrawal",label:"Withdrawal",label_key:"admin_ff_name_withdrawal",description_key:"admin_ff_desc_withdrawal",category:"wallet",icon:"fa-arrow-up",order:31},
 Feature{key:"vip",label:"VIP",label_key:"admin_ff_name_vip",description_key:"admin_ff_desc_vip",category:"rewards",icon:"fa-crown",order:40},
 Feature{key:"cashback",label:"Cashback",label_key:"admin_ff_name_cashback",description_key:"admin_ff_desc_cashback",category:"rewards",icon:"fa-rotate-left",order:41},
 Feature{key:"referral",label:"Referral",label_key:"admin_ff_name_referral",description_key:"admin_ff_desc_referral",category:"rewards",icon:"fa-user-group",order:42},
 Feature{key:"missions",label:"Missions",label_key:"admin_ff_name_missions",description_key:"admin_ff_desc_missions",category:"rewards",icon:"fa-list-check",order:43},
 Feature{key:"lucky_wheel",label:"Lucky Wheel",label_key:"admin_ff_name_lucky_wheel",description_key:"admin_ff_desc_lucky_wheel",category:"rewards",icon:"fa-compact-disc",order:44},
 Feature{key:"daily_rewards",label:"Daily Rewards",label_key:"admin_ff_name_daily_rewards",description_key:"admin_ff_desc_daily_rewards",category:"rewards",icon:"fa-gift",order:45},
 Feature{key:"free_bet",label:"Free Bet",label_key:"admin_ff_name_free_bet",description_key:"admin_ff_desc_free_bet",category:"rewards",icon:"fa-hand-holding-dollar",order:46},
 Feature{key:"leaderboard",label:"Leaderboard",label_key:"admin_ff_name_leaderboard",description_key:"admin_ff_desc_leaderboard",category:"rewards",icon:"fa-ranking-star",order:47},
 Feature{key:"promotions",label:"Promotions",label_key:"admin_ff_name_promotions",description_key:"admin_ff_desc_promotions",category:"rewards",icon:"fa-bullhorn",order:48},
 Feature{key:"live_chat",label:"Live Support Chat",label_key:"admin_ff_name_live_chat",description_key:"admin_ff_desc_live_chat",category:"communication",icon:"fa-headset",order:50},
 Feature{key:"news",label:"News",label_key:"admin_ff_name_news",description_key:"admin_ff_desc_news",category:"communication",icon:"fa-newspaper",order:52},
 Feature{key:"notifications",label:"Notifications",label_key:"admin_ff_name_notifications",description_key:"admin_ff_desc_notifications",category:"communication",icon:"fa-bell",order:53},
];
pub const CATEGORIES:&[(&str,&str,&str,i64)]=&[("gaming","Gaming","admin_ff_cat_gaming",1),("sports","Sports","admin_ff_cat_sports",2),("wallet","Wallet","admin_ff_cat_wallet",3),("rewards","Rewards","admin_ff_cat_rewards",4),("communication","Communication","admin_ff_cat_communication",5),("feature","General","admin_ff_cat_feature",6),("maintenance","Maintenance","admin_ff_cat_maintenance",7),("beta","Beta","admin_ff_cat_beta",8),("security","Security","admin_ff_cat_security",9),("api","API","admin_ff_cat_api",10)];

pub fn get(key:&str)->Option<&'static Feature>{FEATURES.iter().find(|f|f.key==key)}
fn cat(c:&str)->Option<&'static (&'static str,&'static str,&'static str,i64)>{CATEGORIES.iter().find(|x|x.0==c)}
pub fn category_order(c:&str)->i64{cat(c).map_or(99,|x|x.3)}
pub fn category_label(c:&str)->&str{cat(c).map_or(c,|x|x.1)}
pub fn category_label_key(c:&str)->Option<&str>{cat(c).map(|x|x.2)}
/// $features: DB মান, না থাকলে default (সব true)
pub fn enabled_map(flags:&Value)->Value{
 let mut m=Map::new();
 for f in FEATURES{ m.insert(f.key.into(), flags.get(f.key).cloned().unwrap_or(json!(true))); }
 m.into()
}
/// $flags: সারিগুলোতে registry তথ্য যোগ করে category/order অনুযায়ী সাজিয়ে group
pub fn flag_groups(rows:&Value)->(Value,Value){
 let mut flags:Vec<Value>=rows.as_array().cloned().unwrap_or_default().into_iter().map(|mut row|{
   let key=row.get("key").and_then(Value::as_str).unwrap_or("").to_string();
   let category=row.get("category").and_then(Value::as_str).unwrap_or("").to_string();
   let meta=get(&key);
   if let Some(o)=row.as_object_mut(){
     o.insert("icon".into(),json!(meta.map_or("fa-flag",|m|m.icon)));
     o.insert("sortOrder".into(),json!(meta.map_or(900,|m|m.order)));
     o.insert("managed".into(),json!(meta.is_some()));
     o.insert("labelKey".into(),meta.map_or(Value::Null,|m|json!(m.label_key)));
     o.insert("descriptionKey".into(),meta.map_or(Value::Null,|m|json!(m.description_key)));
     o.insert("categoryLabel".into(),json!(category_label(&category)));
     o.insert("categoryLabelKey".into(),category_label_key(&category).map_or(Value::Null,|k|json!(k)));
   }
   row
 }).collect();
 flags.sort_by_key(|f|(category_order(f.get("category").and_then(Value::as_str).unwrap_or("")),f.get("sortOrder").and_then(Value::as_i64).unwrap_or(900)));
 let mut groups:Vec<Value>=Vec::new();
 for flag in &flags{
   let category=flag.get("category").and_then(Value::as_str).unwrap_or("");
   if let Some(g)=groups.iter_mut().find(|g|g.get("category").and_then(Value::as_str)==Some(category)){
     g["flags"].as_array_mut().unwrap().push(flag.clone());
   } else {
     groups.push(json!({"category":category,"label":category_label(category),"labelKey":category_label_key(category),"flags":[flag]}));
   }
 }
 (flags.into(),groups.into())
}
#[cfg(test)]
mod tests{use super::*;
 #[test] fn registry(){
  assert_eq!(FEATURES.len(),21);
  assert_eq!(enabled_map(&json!({"games":false}))["games"],json!(false));
  assert_eq!(enabled_map(&json!({}))["deposit"],json!(true));
  let (flags,groups)=flag_groups(&json!([{"key":"custom_x","category":"beta"},{"key":"games","category":"gaming"}]));
  assert_eq!(flags[0]["key"],json!("games")); assert_eq!(flags[0]["managed"],json!(true));
  assert_eq!(flags[1]["icon"],json!("fa-flag")); assert_eq!(groups.as_array().unwrap().len(),2);
 }
}
