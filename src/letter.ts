/**
 * The letter on a repository's tile (BD-003, decision 0004): the name's first letter, with the marks that belong to it,
 * in upper case where upper case is still one letter ("ß" stays "ß"). A name with no letter shows its first digit, and
 * a name with neither shows "#". Names are compared in their composed form, so "e" with a combining accent is "É".
 */
export function letterOf(name: string): string {
  const composed = name.normalize("NFC");
  const letter = /\p{L}\p{M}*/u.exec(composed)?.[0];
  if (letter !== undefined) {
    const upper = letter.toUpperCase();
    return [...upper].length === [...letter].length ? upper : letter;
  }
  return /\p{Nd}/u.exec(composed)?.[0] ?? "#";
}
