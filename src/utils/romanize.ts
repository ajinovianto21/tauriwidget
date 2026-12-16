const CHOSEONG = [
  "g",
  "kk",
  "n",
  "d",
  "tt",
  "r",
  "m",
  "b",
  "pp",
  "s",
  "ss",
  "",
  "j",
  "jj",
  "ch",
  "k",
  "t",
  "p",
  "h",
];

const JUNGSEONG = [
  "a",
  "ae",
  "ya",
  "yae",
  "eo",
  "e",
  "yeo",
  "ye",
  "o",
  "wa",
  "wae",
  "oe",
  "yo",
  "u",
  "wo",
  "we",
  "wi",
  "yu",
  "eu",
  "ui",
  "i",
];

const JONGSEONG = [
  "",
  "k",
  "k",
  "k",
  "n",
  "n",
  "n",
  "t",
  "l",
  "k",
  "m",
  "p",
  "l",
  "l",
  "p",
  "l",
  "m",
  "p",
  "p",
  "t",
  "t",
  "ng",
  "t",
  "t",
  "k",
  "t",
  "p",
  "t",
];

// Liaison consonant when followed by silent ㅇ (choseong index 11)
const LIAISON_FINAL: Record<number, string> = {
  1: "g",   // ㄱ
  2: "kk",  // ㄲ
  4: "n",   // ㄴ
  7: "d",   // ㄷ
  8: "r",   // ㄹ
  16: "m",  // ㅁ
  17: "b",  // ㅂ
  19: "s",  // ㅅ
  20: "ss", // ㅆ
  22: "j",  // ㅈ
  23: "ch", // ㅊ
  24: "k",  // ㅋ
  25: "t",  // ㅌ
  26: "p",  // ㅍ
};

function isHangulSyllable(code: number): boolean {
  return code >= 0xac00 && code <= 0xd7a3;
}

export function hasHangul(text: string): boolean {
  for (let i = 0; i < text.length; i++) {
    if (isHangulSyllable(text.charCodeAt(i))) return true;
  }
  return false;
}

export function romanizeKorean(text: string): string {
  if (!hasHangul(text)) return text;

  let out = "";
  let i = 0;

  while (i < text.length) {
    const code = text.charCodeAt(i);
    if (!isHangulSyllable(code)) {
      out += text[i];
      i++;
      continue;
    }

    const offset = code - 0xac00;
    const cho = Math.floor(offset / (21 * 28));
    const jung = Math.floor((offset % (21 * 28)) / 28);
    const jong = offset % 28;

    let initial = CHOSEONG[cho];
    let final = JONGSEONG[jong];

    // Check previous syllable for ㄹ + ㄹ -> ll or liaison
    if (i > 0 && isHangulSyllable(text.charCodeAt(i - 1))) {
      const prevOffset = text.charCodeAt(i - 1) - 0xac00;
      const prevJong = prevOffset % 28;
      if (prevJong === 8 && cho === 5) {
        initial = "l";
      } else if (cho === 11 && LIAISON_FINAL[prevJong]) {
        initial = LIAISON_FINAL[prevJong];
      }
    }

    // If current final carries over to next syllable's silent ㅇ, drop it from current coda
    if (i + 1 < text.length && isHangulSyllable(text.charCodeAt(i + 1))) {
      const nextOffset = text.charCodeAt(i + 1) - 0xac00;
      const nextCho = Math.floor(nextOffset / (21 * 28));
      if (nextCho === 11 && LIAISON_FINAL[jong]) {
        final = "";
      }
    }

    out += initial + JUNGSEONG[jung] + final;
    i++;
  }

  return out;
}
