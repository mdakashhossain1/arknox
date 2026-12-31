/** Splits a heading such as "Our *services*" into plain and highlighted parts. */
export function marked(text: string): { text: string; mark: boolean }[] {
  return text
    .split('*')
    .map((part, index) => ({ text: part, mark: index % 2 === 1 }))
    .filter((part) => part.text !== '');
}

export const plain = (text: string) => text.replaceAll('*', '');
