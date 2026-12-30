// สร้างค่าอ้างอิงใหม่: node crates/pos-core/tests/promptpay_vectors.mjs > crates/pos-core/tests/promptpay_vectors.txt
import generate from "promptpay-qr";
for (const [id, satang] of [
  ["0812345678", 1], ["0812345678", 10000], ["081-234-5678", 123456],
  ["0999999999", 999999999], ["1234567890123", 4205], ["0105551234567", 700],
]) console.log([id, satang, generate(id, { amount: satang / 100 })].join("\t"));
