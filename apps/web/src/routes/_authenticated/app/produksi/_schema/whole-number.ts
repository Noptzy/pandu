import { z } from "zod"

const WHOLE = /^(\d+|\d{1,3}(\.\d{3})+)$/

export function parseWhole(text: string): number | null {
	const trimmed = text.trim()
	return WHOLE.test(trimmed) ? Number(trimmed.replaceAll(".", "")) : null
}

export function wholeBetween(minimum: number, maximum: number, message: string) {
	return z.string().refine((text) => {
		const value = parseWhole(text)
		return value !== null && value >= minimum && value <= maximum
	}, message)
}
