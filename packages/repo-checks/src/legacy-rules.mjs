// The exception list for old code may only shrink.

/**
 * @param {string[]} found violations in the code now
 * @param {string[]} listed violations the list excuses
 * @returns {string[]}
 */
export function compareWithLegacy(found, listed) {
  const now = new Set(found);
  const excused = new Set(listed);
  return [
    ...[...now].filter((item) => !excused.has(item)).map((item) => `new violation: ${item}`),
    ...[...excused]
      .filter((item) => !now.has(item))
      .map((item) => `fixed, remove it from the list: ${item}`),
  ];
}
