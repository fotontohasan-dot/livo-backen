// এখন যে ধরনের hash লেখা হয় (ARGON2_WRITE), শুধু সেটাই মানে
const { writesArgon } = require('../../services/passwordHash');

const currentFormat = () => (writesArgon() ? /^\$argon2id\$v=19\$m=19456,t=2,p=1\$/ : /^\$2[aby]\$/);
/** hash মেলানোর আসল লাইব্রেরি-ফাংশনে নজর: ইউজার না থাকলেও ভারী কাজটা সত্যিই চলে কি না */
const spyOnCompare = () => (writesArgon() ? jest.spyOn(require('@node-rs/argon2'), 'verify') : jest.spyOn(require('bcryptjs'), 'compare'));

module.exports = { currentFormat, spyOnCompare };
