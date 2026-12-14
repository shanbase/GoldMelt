use std::time::Instant;

// Tokenizer benchmark: split an embedded paragraph (202 words, kept
// byte-identical in tokens.gold) into words 200 times and hash every
// word with h = 0; for each byte b: h = (h * 31 + b) % 1000000007.
// The checksum is the sum of all word hashes. Words are maximal runs
// separated by ASCII whitespace (space, tab, newline, carriage
// return) on the Gold side via text.split_words; the Rust side uses
// split_whitespace, which agrees because the paragraph contains only
// plain ASCII letters, spaces, and newlines. The 200 repetitions of
// split + hash are timed; the paragraph literal itself is setup.

const PARAGRAPH: &str = "The gold river runs cold and clear through the pine valley where the old mill town wakes before dawn and the ferry crosses twice each morning carrying bread milk letters and news from the villages upstream.\nIn the workshop above the water wheel a clockmaker named Elena repairs brass gears with patient hands while her brother Tomas mends nets masts sails and ropes along the stone quay.\nEvery autumn the orchards turn copper and gold and the harvest crews fill wooden crates with apples pears plums and grapes for the market square.\nChildren race paper boats beneath the bridge and chase trout shadows in the shallows when summer evenings stay warm until the stars appear above the dark ridge.\nTravelers say the valley sounds like a bell at harvest time when carts rattle over cobbles and the church tower strikes the hour for workers returning home through fields of barley oats and flowering beans.\nWinter locks the river in bright ice and woodcutters haul sleds of oak and pine toward the sawmill while smoke rises straight from every chimney in the narrow lanes below the hill.\nAt night the ferryman counts lanterns reflected in black water before he locks the iron gate.";

fn hash_word(word: &str) -> i64 {
    let mut h: i64 = 0;
    for &b in word.as_bytes() {
        h = (h * 31 + b as i64) % 1_000_000_007;
    }
    h
}

fn main() {
    let mut checksum: i64 = 0;

    let start = Instant::now();
    for _rep in 0..200 {
        for word in PARAGRAPH.split_whitespace() {
            checksum += hash_word(word);
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!("tokens checksum={} elapsed={:.6}", checksum, elapsed);
}
