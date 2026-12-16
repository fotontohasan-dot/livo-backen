// services/gameNames.js
// ---------------------------------------------------------------------------
// প্রোভাইডারের দেওয়া চীনা গেম-নামের ইংরেজি/বাংলা প্রদর্শন-নাম। ডাটাবেসের `games.name` বদলায় না
// (sync ও ছবি-মেলানো ওই নামেই চলে); শুধু পেজে দেখানোর সময় সাইটের ভাষা অনুযায়ী নাম বসে:
//   en → ইংরেজি, bn → বাংলা। তালিকায় নেই এমন নাম যেমন আছে তেমনই থাকে।
// DB Live-এর গেম টাইপ provider_game_id ("type-2006") দিয়ে মেলে, DB Slots নামের চীনা লেখা দিয়ে।
// ---------------------------------------------------------------------------

const SLOTS = {
  '万圣狂欢夜': ['Halloween Carnival Night', 'হ্যালোউইন কার্নিভাল নাইট'],
  '丧尸之战': ['Zombie War', 'জম্বি ওয়ার'],
  '九线拉王': ['Nine Line King', 'নাইন লাইন কিং'],
  '五号宝藏': ['Treasure No. 5', 'ট্রেজার নম্বর ৫'],
  '仙境传说': ['Fairyland Legend', 'ফেয়ারিল্যান্ড লেজেন্ড'],
  '八宝黄龙': ['Eight Treasures Golden Dragon', 'এইট ট্রেজারস গোল্ডেন ড্রাগন'],
  '冰与火之歌': ['Song of Ice and Fire', 'সং অফ আইস অ্যান্ড ফায়ার'],
  '冰川时代': ['Ice Age', 'আইস এজ'],
  '冰球联盟': ['Ice Hockey League', 'আইস হকি লিগ'],
  '决战世界杯': ['World Cup Showdown', 'ওয়ার্ল্ড কাপ শোডাউন'],
  '功夫熊猫': ['Kung Fu Panda', 'কুংফু পান্ডা'],
  '博雅刮刮乐': ['Boya Scratch Cards', 'বোয়া স্ক্র্যাচ কার্ডস'],
  '咏春叶问': ['Wing Chun Ip Man', 'উইং চুন ইপ ম্যান'],
  '哪吒2': ['Ne Zha 2', 'নেজা ২'],
  '多福多财街机版': ['Fortune and Blessings Arcade', 'ফরচুন অ্যান্ড ব্লেসিংস আর্কেড'],
  '大富大贵': ['Great Wealth and Honor', 'গ্রেট ওয়েলথ অ্যান্ড অনার'],
  '大话西游': ['A Chinese Odyssey', 'আ চাইনিজ ওডিসি'],
  '大闹天宫': ['Havoc in Heaven', 'হ্যাভক ইন হেভেন'],
  '女神雅典娜': ['Goddess Athena', 'গডেস অ্যাথেনা'],
  '宙斯': ['Zeus', 'জিউস'],
  '寻妖录': ['Monster Hunt Chronicles', 'মনস্টার হান্ট ক্রনিকলস'],
  '幸运金铲': ['Lucky Golden Shovel', 'লাকি গোল্ডেন শোভেল'],
  '幸运魔力球': ['Lucky Magic Ball', 'লাকি ম্যাজিক বল'],
  '怪盗女神': ['Phantom Thief Goddess', 'ফ্যান্টম থিফ গডেস'],
  '招财金蟾': ['Fortune Golden Toad', 'ফরচুন গোল্ডেন টোড'],
  '摇钱树': ['Money Tree', 'মানি ট্রি'],
  '无尽宝藏': ['Endless Treasure', 'এন্ডলেস ট্রেজার'],
  '梦幻嘉年华': ['Dream Carnival', 'ড্রিম কার্নিভাল'],
  '森林舞会': ['Forest Party', 'ফরেস্ট পার্টি'],
  '植物大战僵尸': ['Plants vs Zombies', 'প্ল্যান্টস ভার্সাস জম্বিস'],
  '水果发发发': ['Fruit Fortune', 'ফ্রুট ফরচুন'],
  '水果超市': ['Fruit Supermarket', 'ফ্রুট সুপারমার্কেট'],
  '水浒Q传': ['Water Margin Q', 'ওয়াটার মার্জিন কিউ'],
  '活宝兔': ['Funny Rabbit', 'ফানি র‍্যাবিট'],
  '海神波塞冬': ['Sea God Poseidon', 'সি গড পোসেইডন'],
  '深夜食堂': ['Midnight Diner', 'মিডনাইট ডাইনার'],
  '深海探宝': ['Deep Sea Treasure Hunt', 'ডিপ সি ট্রেজার হান্ট'],
  '渔童钓宝': ['Fishing Boy Treasure', 'ফিশিং বয় ট্রেজার'],
  '灌篮高手': ['Slam Dunk', 'স্ল্যাম ডাঙ্ক'],
  '灵蛇传说': ['Spirit Snake Legend', 'স্পিরিট স্নেক লেজেন্ড'],
  '爱尔兰精灵': ['Irish Leprechaun', 'আইরিশ লেপ্রেচন'],
  '牛气冲天': ['Soaring Bull', 'সোয়ারিং বুল'],
  '特洛伊木马': ['Trojan Horse', 'ট্রোজান হর্স'],
  '王国纪元': ['Rise of Kingdoms', 'রাইজ অফ কিংডমস'],
  '甜点消消乐': ['Dessert Match', 'ডেজার্ট ম্যাচ'],
  '疯狂小玛莉': ['Crazy Mary', 'ক্রেজি ম্যারি'],
  '百万金轮': ['Million Gold Wheel', 'মিলিয়ন গোল্ড হুইল'],
  '皇室战争': ['Clash Royale', 'ক্ল্যাশ রয়্যাল'],
  '盗墓笔记': ['Tomb Raider Notes', 'টম্ব রেইডার নোটস'],
  '盗墓笔记2': ['Tomb Raider Notes 2', 'টম্ব রেইডার নোটস ২'],
  '盗贼之海': ['Sea of Thieves', 'সি অফ থিভস'],
  '真金拉霸': ['Real Gold Slots', 'রিয়েল গোল্ড স্লটস'],
  '神庙探险': ['Temple Adventure', 'টেম্পল অ্যাডভেঞ্চার'],
  '神灯传说': ['Magic Lamp Legend', 'ম্যাজিক ল্যাম্প লেজেন্ড'],
  '福喵招财': ['Lucky Cat Fortune', 'লাকি ক্যাট ফরচুন'],
  '糖果来了': ['Candy Is Coming', 'ক্যান্ডি ইজ কামিং'],
  '糖果猫': ['Candy Cat', 'ক্যান্ডি ক্যাট'],
  '经典拉霸': ['Classic Slots', 'ক্লাসিক স্লটস'],
  '经典拉霸2': ['Classic Slots 2', 'ক্লাসিক স্লটস ২'],
  '绝地求生': ['Survival Showdown', 'সারভাইভাল শোডাউন'],
  '维加斯火箭': ['Vegas Rocket', 'ভেগাস রকেট'],
  '花开富贵': ['Blooming Riches', 'ব্লুমিং রিচেস'],
  '花木兰': ['Hua Mulan', 'হুয়া মুলান'],
  '西部警长': ['Western Sheriff', 'ওয়েস্টার্ন শেরিফ'],
  '财富连连': ['Wealth Streak', 'ওয়েলথ স্ট্রিক'],
  '财神到': ['God of Wealth Arrives', 'গড অফ ওয়েলথ অ্যারাইভস'],
  '财神的宝藏': ["God of Wealth's Treasure", 'গড অফ ওয়েলথস ট্রেজার'],
  '赤壁之战': ['Battle of Red Cliffs', 'ব্যাটল অফ রেড ক্লিফস'],
  '超级ACE': ['Super ACE', 'সুপার এস'],
  '超级马里奥': ['Super Mario', 'সুপার মারিও'],
  '遗迹探险': ['Ruins Adventure', 'রুইনস অ্যাডভেঞ্চার'],
  '金吉报喜': ['Golden Rooster Good News', 'গোল্ডেন রুস্টার গুড নিউজ'],
  '金币大师爆富计划': ['Coin Master Wealth Plan', 'কয়েন মাস্টার ওয়েলথ প্ল্যান'],
  '金玉满堂': ['Treasures Fill the Hall', 'ট্রেজারস ফিল দ্য হল'],
  '金色道虎': ['Golden Tiger Path', 'গোল্ডেন টাইগার পাথ'],
  '金色道龙': ['Golden Dragon Path', 'গোল্ডেন ড্রাগন পাথ'],
  '金鼓迎福': ['Golden Drum Fortune', 'গোল্ডেন ড্রাম ফরচুন'],
  '钻石永恒': ['Diamond Eternal', 'ডায়মন্ড ইটারনাল'],
  '钻石永恒加强版': ['Diamond Eternal Deluxe', 'ডায়মন্ড ইটারনাল ডিলাক্স'],
  '闪电狗': ['Lightning Dog', 'লাইটনিং ডগ'],
  '马到金来': ['Horse Brings Gold', 'হর্স ব্রিংস গোল্ড'],
  '魔力宝箱': ['Magic Treasure Chest', 'ম্যাজিক ট্রেজার চেস্ট'],
  '魔童降世': ['Birth of the Demon Child', 'বার্থ অফ দ্য ডেমন চাইল্ড'],
  '麻将来了': ['Mahjong Is Here', 'মাহজং ইজ হিয়ার'],
  '麻将来了2': ['Mahjong Is Here 2', 'মাহজং ইজ হিয়ার ২'],
  '麻将来了3': ['Mahjong Is Here 3', 'মাহজং ইজ হিয়ার ৩'],
  '麻将来了4': ['Mahjong Is Here 4', 'মাহজং ইজ হিয়ার ৪'],
  '麻将来了5': ['Mahjong Is Here 5', 'মাহজং ইজ হিয়ার ৫'],
  '黄金列车': ['Golden Train', 'গোল্ডেন ট্রেন'],
  '黄金矿工': ['Gold Miner', 'গোল্ড মাইনার'],
  '齐天大圣': ['Monkey King', 'মাঙ্কি কিং'],
  '龙之财富': ["Dragon's Fortune", 'ড্রাগনস ফরচুন'],
  '龙凤呈祥': ['Dragon and Phoenix', 'ড্রাগন অ্যান্ড ফিনিক্স']
};

// DB Live গেম টাইপ (docs §6.4) — [ইংরেজি, বাংলা]
const LIVE = {
  2001: ['Classic Baccarat', 'ক্লাসিক ব্যাকারাট'], 2002: ['Speed Baccarat', 'স্পিড ব্যাকারাট'],
  2003: ['Squeeze Baccarat', 'স্কুইজ ব্যাকারাট'], 2004: ['VIP Baccarat', 'ভিআইপি ব্যাকারাট'],
  2005: ['Co-Squeeze Baccarat', 'কো-স্কুইজ ব্যাকারাট'], 2006: ['Dragon Tiger', 'ড্রাগন টাইগার'],
  2007: ['Roulette', 'রুলেট'], 2008: ['Sic Bo', 'সিক বো'], 2009: ['Niu Niu', 'নিউ নিউ'],
  2010: ['Win Three Cards', 'উইন থ্রি কার্ডস'], 2011: ['Three Face', 'থ্রি ফেস'],
  2013: ['Multi-Table', 'মাল্টি-টেবিল'], 2014: ['High Roller Baccarat', 'হাই রোলার ব্যাকারাট'],
  2016: ['Insurance Baccarat', 'ইন্স্যুরেন্স ব্যাকারাট'], 2019: ["Texas Hold'em", 'টেক্সাস হোল্ডেম'],
  2020: ['Fan Tan', 'ফ্যান ট্যান'], 2021: ['Blackjack', 'ব্ল্যাকজ্যাক'], 2022: ['Xoc Dia', 'জক দিয়া'],
  2023: ['Wenzhou Pai Gow', 'ওয়েনঝৌ পাই গাও'], 2025: ['Andar Bahar', 'আন্দার বাহার'],
  2026: ['Teen Patti', 'তিন পাত্তি'], 2030: ['Anchor Baccarat', 'অ্যাঙ্কর ব্যাকারাট'],
  2034: ['Lightning Baccarat', 'লাইটনিং ব্যাকারাট'], 2037: ["Casino Hold'em", 'ক্যাসিনো হোল্ডেম'],
  2038: ['Phone-Bet Baccarat', 'ফোন-বেট ব্যাকারাট'], 2039: ['Lucky Roulette', 'লাকি রুলেট']
};
const LOBBY = { 'db-live': ['DB Live Casino', 'ডিবি লাইভ ক্যাসিনো'], 'db-slots': ['DB Slots', 'ডিবি স্লটস'] };

const CJK = /[\u3400-\u9fff]/;
const norm = (s) => String(s || '').normalize('NFKC').replace(/\s+/g, '').trim();
const SLOTS_N = new Map(Object.entries(SLOTS).map(([k, v]) => [norm(k), v]));

function pairFor(g) {
  if (!g) return null;
  const pid = String(g.provider_game_id || '');
  if (g.provider === 'db-live') {
    if (pid === 'lobby') return LOBBY['db-live'];
    const m = /^type-(\d+)$/.exec(pid);
    if (m && LIVE[m[1]]) return LIVE[m[1]];
  }
  if (g.provider === 'db-slots' && pid === 'lobby') return LOBBY['db-slots'];
  return SLOTS_N.get(norm(g.name)) || null;
}

/** সাইটের ভাষা অনুযায়ী দেখানোর নাম; অনুবাদ না থাকলে আসল নাম। */
function displayName(g, lang) {
  const p = pairFor(g);
  if (!p) return g.name;
  return lang === 'bn' ? p[1] : p[0];
}

/** গেমের তালিকার name বদলে সাইটের ভাষার নাম বসায় (আসল নাম name_original-এ)। */
function localizeGames(games, lang) {
  if (!Array.isArray(games)) return games;
  return games.map((g) => {
    const name = displayName(g, lang);
    return name === g.name ? g : { ...g, name, name_original: g.name };
  });
}

/** সার্চ: ইংরেজি/বাংলা নামে খুঁজলে যে চীনা নাম ও DB Live টাইপ আইডি মেলে। */
function searchKeys(q) {
  const s = String(q || '').trim().toLowerCase();
  if (s.length < 2 || CJK.test(s)) return { names: [], liveIds: [] };
  const hit = (p) => p[0].toLowerCase().includes(s) || p[1].includes(s);
  const names = Object.entries(SLOTS).filter(([, p]) => hit(p)).map(([k]) => k);
  const liveIds = Object.entries(LIVE).filter(([, p]) => hit(p)).map(([id]) => `type-${id}`);
  return { names, liveIds };
}

module.exports = { displayName, localizeGames, searchKeys, SLOTS, LIVE };
