const STEPS: Readonly<Record<string, number>> = {
	ArrowDown: 1,
	ArrowRight: 1,
	ArrowUp: -1,
	ArrowLeft: -1,
}

export function neighborShape(
	ids: readonly number[],
	current: number,
	key: string,
): number | undefined {
	const step = STEPS[key]
	if (step === undefined || ids.length === 0) return undefined
	return ids[(ids.indexOf(current) + step + ids.length) % ids.length]
}
