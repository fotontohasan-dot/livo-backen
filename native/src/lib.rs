//! Livo-র Rust কোর। Node এটা WebAssembly হিসেবে চালায় (utils/rustCore.js)।
//! কল দুই ধরনের: JSON ঢোকে-বেরোয়, নয়তো সরাসরি সংখ্যা (money.rs)। কোনো I/O নেই।
mod content;
pub mod game_match;
pub mod js;
pub mod live_cards;
pub mod money;
pub mod password;
pub mod sms;

use serde_json::Value;

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}

/// মেমরি ছাড়ার আগে মুছে দেয় — ইনপুটে পাসওয়ার্ড থাকতে পারে।
///
/// # Safety
/// `ptr`/`len` অবশ্যই `alloc` বা কোনো কলের ফেরত দেওয়া জোড়া হতে হবে, এবং একবারই ছাড়া যাবে।
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    let mut b = Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len));
    for x in b.iter_mut() {
        std::ptr::write_volatile(x, 0);
    }
}

fn reply(v: &Value) -> u64 {
    let out = v.to_string().into_bytes().into_boxed_slice();
    let len = out.len() as u64;
    ((Box::into_raw(out) as *mut u8 as usize as u64) << 32) | len
}

macro_rules! exports {
    ($($name:ident => $f:path),+ $(,)?) => {$(
        /// # Safety
        /// `ptr`/`len` অবশ্যই `alloc`-এর দেওয়া এবং UTF-8 JSON-এ ভরা হতে হবে।
        #[no_mangle]
        pub unsafe extern "C" fn $name(ptr: *const u8, len: usize) -> u64 {
            let input: Value = serde_json::from_slice(std::slice::from_raw_parts(ptr, len)).expect("invalid JSON input");
            reply(&$f(&input))
        }
    )+};
}

exports! {
    live_constants => live_cards::constants,
    live_decode_cards => live_cards::decode_cards_json,
    live_evaluate_bull => live_cards::evaluate_bull_json,
    live_parse_result => live_cards::parse_result,
    live_resolve_kind => live_cards::resolve_game_kind,
    live_describe_pai_gow => live_cards::describe_pai_gow_json,
    password_constants => password::constants,
    password_validate => password::validate,
    content_constants => content::constants,
    content_check => content::check,
    game_constants => game_match::constants,
    game_normalize => game_match::normalize_json,
    game_strip_copy_number => game_match::strip_copy_number_json,
    game_keys_for => game_match::keys_for_json,
    game_match => game_match::match_game,
    sms_constants => sms::constants,
    sms_parse => sms::parse,
    sms_normalize => sms::normalize_json,
    sms_to_paisa => sms::to_paisa_json,
    sms_parse_time => sms::parse_time_json,
    sms_normalize_phone => sms::normalize_phone_json,
    sms_same_number => sms::same_number,
    money_parse_number => money::parse_number,
    money_constants => money::constants,
    money_acca_price => money::acca_price,
    money_referral_slab => money::referral_slab,
    money_referral_tier => money::referral_tier,
    money_expiry_shares => money::expiry_shares,
    money_prize_split => money::prize_split,
}

/// # Safety
/// `ptr`/`len` অবশ্যই `alloc`-এর দেওয়া হতে হবে। এখানে ইনপুট JSON নয়, ছবির বাইট।
#[no_mangle]
pub unsafe extern "C" fn image_size(ptr: *const u8, len: usize) -> u64 {
    reply(&game_match::image_size(std::slice::from_raw_parts(ptr, len)))
}
