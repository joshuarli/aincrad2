// Selected positions are bounded by the array length before each access.
// oxlint-disable typescript/no-non-null-assertion

/**
 * Keep a sorted, bounded set of scores. Insertion is cheap for small result
 * limits and equal scores retain their input order, matching a stable full sort.
 */
export function selectTop<T>(items: Iterable<T>, limit: number, scoreOf: (item: T) => number): T[] {
  if (limit === 0) return [];
  const selected: { item: T; score: number }[] = [];
  for (const item of items) {
    const score = scoreOf(item);
    if (selected.length === limit && score <= selected[limit - 1]!.score) continue;
    let position = selected.length;
    while (position > 0 && score > selected[position - 1]!.score) position--;
    selected.splice(position, 0, { item, score });
    if (selected.length > limit) selected.pop();
  }
  return selected.map(({ item }) => item);
}
