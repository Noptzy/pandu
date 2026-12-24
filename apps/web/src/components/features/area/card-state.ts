import { CARD_STATE, type CardState } from "./area-card-copy.ts"

export type CardQuery = {
	readonly data: unknown
	readonly isError: boolean
	readonly isFetching: boolean
}

export function toCardState(query: CardQuery): CardState {
	if (query.data) return CARD_STATE.ready
	if (query.isError && !query.isFetching) return CARD_STATE.error
	return CARD_STATE.loading
}
