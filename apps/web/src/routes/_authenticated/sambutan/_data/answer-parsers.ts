import {
	CUSTOMER,
	type Customer,
	FNB_TYPE,
	type FnbType,
	PRICE_RANGE,
	type PriceRange,
	STAGE,
	type Stage,
} from "../_constants/welcome-values.ts"

function matchValue<T extends string>(values: readonly T[], value: string): T | null {
	return values.find((candidate) => candidate === value) ?? null
}

export function parseStage(value: string): Stage | null {
	return matchValue(Object.values(STAGE), value)
}

export function parseFnbType(value: string): FnbType | null {
	return matchValue(Object.values(FNB_TYPE), value)
}

export function parsePriceRange(value: string): PriceRange | null {
	return matchValue(Object.values(PRICE_RANGE), value)
}

export function parseCustomers(values: readonly string[]): Customer[] {
	const allowed = Object.values(CUSTOMER)
	return values.flatMap((value) => {
		const customer = matchValue(allowed, value)
		return customer === null ? [] : [customer]
	})
}
