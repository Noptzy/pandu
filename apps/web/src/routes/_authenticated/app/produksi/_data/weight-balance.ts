import { CRITERIA, type CriterionKey, type WeightMap } from "../_constants/criteria.ts"

export const WEIGHT_TOTAL = 100
export const WEIGHT_STEP = 5
export const SLIDER_MAX = 60

const KEYS = CRITERIA.map((criterion) => criterion.key)

export function totalWeight(weights: WeightMap): number {
	return KEYS.reduce((sum, key) => sum + weights[key], 0)
}

export function sliderMax(weights: WeightMap): number {
	return KEYS.some((key) => weights[key] > SLIDER_MAX) ? WEIGHT_TOTAL : SLIDER_MAX
}

export function toWeightMap(source: Partial<Record<CriterionKey, number | null>>): WeightMap {
	const entries = KEYS.map((key) => [key, source[key] ?? 0])
	return Object.fromEntries(entries) as WeightMap
}

function nextReceiver(total: number, bases: number[], given: number[], room: number[]): number {
	const sum = bases.reduce((all, base) => all + base, 0)
	const used = room.filter((index) => (bases[index] ?? 0) > 0)
	const pool = used.length > 0 ? used : room
	const gap = (index: number) => {
		const wanted = sum > 0 ? (total * (bases[index] ?? 0)) / sum : total / bases.length
		return wanted - (given[index] ?? 0)
	}
	return pool.reduce((best, index) => (gap(index) > gap(best) ? index : best), pool[0] ?? -1)
}

function distribute(total: number, bases: number[], cap: number): number[] {
	const given = bases.map(() => 0)
	let left = total
	while (left > 0) {
		const chunk = Math.min(WEIGHT_STEP, left)
		const room = given.flatMap((value, index) => (value + chunk <= cap ? [index] : []))
		const receiver = nextReceiver(total, bases, given, room)
		if (receiver < 0) break
		given[receiver] = (given[receiver] ?? 0) + chunk
		left -= chunk
	}
	return given
}

export function balanceWeights(anchor: WeightMap, key: CriterionKey, value: number): WeightMap {
	const cap = sliderMax(anchor)
	const chosen = Math.min(Math.max(Math.round(value), 0), cap)
	if (chosen === anchor[key]) return anchor
	const others = KEYS.filter((other) => other !== key)
	const shares = distribute(
		WEIGHT_TOTAL - chosen,
		others.map((other) => anchor[other]),
		cap,
	)
	const balanced = { ...anchor, [key]: chosen }
	others.forEach((other, index) => {
		balanced[other] = shares[index] ?? 0
	})
	return balanced
}
