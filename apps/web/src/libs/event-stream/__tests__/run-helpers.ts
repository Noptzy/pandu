import { type EventStreamRequest, runEventStream } from "../run-event-stream.ts"

export interface Token {
	name: string
	value: unknown
}

export const REQUEST: EventStreamRequest = { url: "/api/v1/assistant/stream", body: { q: "halo" } }

export function run(
	options: {
		request?: EventStreamRequest
		signal?: AbortSignal
		parse?: (name: string, data: unknown) => Token | null
		onEvent?: (event: Token) => void
		onOpen?: () => void
	} = {},
) {
	const events: Token[] = []
	const outcome = runEventStream<Token>({
		request: options.request ?? REQUEST,
		signal: options.signal ?? new AbortController().signal,
		parse: options.parse ?? ((name, value) => ({ name, value })),
		onEvent: options.onEvent ?? ((event) => events.push(event)),
		onOpen: options.onOpen,
	})
	return { outcome, events }
}
