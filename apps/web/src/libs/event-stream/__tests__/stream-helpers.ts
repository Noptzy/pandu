import { renderHook } from "@testing-library/react"
import { useEventStream } from "../use-event-stream.ts"

export interface Token {
	name: string
	value: unknown
}

export const REQUEST = { url: "/api/v1/assistant/stream", body: { q: "halo" } }

const parse = (name: string, value: unknown): Token => ({ name, value })

export function mount(onEvent: (event: Token) => void = () => undefined) {
	return renderHook(
		(props: { onEvent: (event: Token) => void }) =>
			useEventStream<Token>({ parse, onEvent: props.onEvent }),
		{ initialProps: { onEvent } },
	)
}
