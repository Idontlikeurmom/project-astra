import fs from 'fs';

const [bundle, out] = process.argv.slice(2);
if (!bundle || !out) {
  console.error('usage: node gen_emoji_data.mjs <vnd-emoji.*.js> <emoji_data.rs>');
  process.exit(1);
}
const src = fs.readFileSync(bundle, 'utf8');
const start = src.indexOf("JSON.parse('{\"emojis\"");
if (start < 0) throw new Error('emoji database not found');
const open = start + 'JSON.parse('.length;
let end = open + 1;
while (src[end] !== "'") end += src[end] === '\\' ? 2 : 1;
const db = JSON.parse((0, eval)(src.slice(open, end + 1)));
const order = ['people', 'nature', 'food', 'activity', 'travel', 'objects', 'symbols', 'flags'];
const rust = (s) => JSON.stringify(s);
const rows = [];
order.forEach((cat, ci) => {
  const [from, to] = db.emojisByCategory[cat];
  for (let i = from; i < to; i++) {
    const e = db.emojis[i];
    const [name, ...aliases] = e.names;
    rows.push(`(${rust(e.surrogates)},${rust(name)},${rust(aliases.join(' '))},${ci},${e.hasDiversity === true})`);
  }
});
// Keep newly standardized Emoji 17 entries available even when the cached
// Discord picker bundle still contains the Emoji 16 table.
const newer = [
  ['🫪', 'distorted_face', 'anxiety bloated panic shocked surprised vulnerable', 0, false],
  ['🫯', 'fight_cloud', 'argument brawl debate disagreement fight ruckus', 0, false],
  ['🫈', 'hairy_creature', 'bigfoot cryptid forest giant sasquatch yeti', 0, false],
  ['🧑‍🩰', 'ballet_dancer', 'ballet graceful perform twirl', 0, true],
  ['🫍', 'orca', 'marine ocean whale', 1, false],
  ['🛘', 'landslide', 'avalanche danger disaster earthquake mountain mudslide rocks', 4, false],
  ['🪊', 'trombone', 'brass instrument jazz music', 5, false],
  ['🪎', 'treasure_chest', 'gem gold jewels loot money prize silver valuables wealth', 5, false],
];
for (const row of newer) {
  if (!rows.some((line) => line.startsWith(`(${rust(row[0])},`))) {
    rows.push(`(${rust(row[0])},${rust(row[1])},${rust(row[2])},${row[3]},${row[4]})`);
  }
}
fs.writeFileSync(out, `#[rustfmt::skip]\npub static EMOJI: &[(&str, &str, &str, u8, bool)] = &[\n${rows.join(',\n')},\n];\n`);
console.log(`${rows.length} emoji`);
