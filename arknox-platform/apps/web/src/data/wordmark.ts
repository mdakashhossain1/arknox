const glyphs: Record<string, string[]> = {
  A: ['01110', '10001', '10001', '11111', '10001', '10001', '10001'],
  R: ['11110', '10001', '10001', '11110', '10100', '10010', '10001'],
  K: ['10001', '10010', '10100', '11000', '10100', '10010', '10001'],
  N: ['10001', '11001', '10101', '10011', '10001', '10001', '10001'],
  O: ['01110', '10001', '10001', '10001', '10001', '10001', '01110'],
  X: ['10001', '10001', '01010', '00100', '01010', '10001', '10001'],
};

export type Dot = { x: number; y: number; on: boolean };

/** Every grid position of the word, 5 columns per letter with one blank column between letters. */
export function dotMatrix(word: string): { dots: Dot[]; columns: number; rows: number } {
  const dots: Dot[] = [];
  [...word].forEach((letter, index) => {
    glyphs[letter].forEach((row, y) => {
      [...row].forEach((cell, x) => dots.push({ x: index * 6 + x, y, on: cell === '1' }));
    });
  });
  return { dots, columns: word.length * 6 - 1, rows: 7 };
}
