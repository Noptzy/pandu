const FRAGMENTS: [&str; 40] = [
    "",
    " ",
    "a",
    "Z",
    "0",
    "9",
    "1234567890",
    "é",
    "咖啡",
    "🙂",
    "İ",
    "ß",
    "\u{a0}",
    "\u{3000}",
    "\u{202e}",
    "\t",
    "\r\n",
    "\0",
    "\u{7f}",
    "-",
    "_",
    ".",
    "..",
    ",",
    ":",
    ";",
    "/",
    "\\",
    "@",
    "%",
    "'",
    "\"",
    "<",
    ">",
    "{",
    "}",
    "rp",
    "2026",
    "=",
    "T",
];

pub const ROUNDS: usize = 4_000;

pub struct Fuzz(u64);

impl Default for Fuzz {
    fn default() -> Self {
        Self(0x9e37_79b9_7f4a_7c15)
    }
}

impl Fuzz {
    pub fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound.max(1)).unwrap_or(1)).unwrap_or_default()
    }

    pub fn text(&mut self, pieces: usize) -> String {
        let count = self.below(pieces + 1);
        (0..count)
            .map(|_| FRAGMENTS[self.below(FRAGMENTS.len())])
            .collect()
    }

    pub fn bytes(&mut self, length: usize) -> Vec<u8> {
        let count = self.below(length + 1);
        (0..count)
            .map(|_| u8::try_from(self.below(256)).unwrap_or_default())
            .collect()
    }
}
