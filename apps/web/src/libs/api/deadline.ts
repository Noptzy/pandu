import { NETWORK_REASON, NetworkError } from "./errors.ts"

export function withDeadline<TValue>(work: Promise<TValue>, limitMs: number): Promise<TValue> {
	let timer: ReturnType<typeof setTimeout> | undefined
	const expired = new Promise<never>((_, reject) => {
		timer = setTimeout(() => reject(new NetworkError(NETWORK_REASON.timeout)), limitMs)
	})
	return Promise.race([work, expired]).finally(() => clearTimeout(timer))
}
