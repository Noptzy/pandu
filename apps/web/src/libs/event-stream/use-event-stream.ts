import { useCallback, useEffect, useRef, useState } from "react"
import {
	type EventStreamOutcome,
	type EventStreamRequest,
	runEventStream,
} from "./run-event-stream.ts"

export type EventStreamStatus = "idle" | "connecting" | "streaming" | "done" | "error"

export interface UseEventStreamOptions<TEvent> {
	parse: (name: string, data: unknown) => TEvent | null
	onEvent: (event: TEvent) => void
}

interface StreamState {
	status: EventStreamStatus
	error: string | null
}

const IDLE: StreamState = { status: "idle", error: null }

function stateFor(outcome: EventStreamOutcome): StreamState {
	if (outcome.status === "error") return { status: "error", error: outcome.message }
	return outcome.status === "done" ? { status: "done", error: null } : IDLE
}

export function useEventStream<TEvent>(options: UseEventStreamOptions<TEvent>) {
	const [state, setState] = useState<StreamState>(IDLE)
	const latest = useRef(options)
	const active = useRef<AbortController | null>(null)

	useEffect(() => {
		latest.current = options
	})

	useEffect(
		() => () => {
			active.current?.abort()
			active.current = null
		},
		[],
	)

	const abort = useCallback(() => {
		active.current?.abort()
		active.current = null
		setState(IDLE)
	}, [])

	const start = useCallback(async (request: EventStreamRequest): Promise<EventStreamOutcome> => {
		active.current?.abort()
		const own = new AbortController()
		active.current = own
		setState({ status: "connecting", error: null })
		const outcome = await runEventStream<TEvent>({
			request,
			signal: own.signal,
			parse: (name, data) => latest.current.parse(name, data),
			onEvent: (event) => latest.current.onEvent(event),
			onOpen: () => {
				if (active.current === own) setState({ status: "streaming", error: null })
			},
		})
		if (active.current === own) {
			active.current = null
			setState(stateFor(outcome))
		}
		return outcome
	}, [])

	return { status: state.status, error: state.error, start, abort }
}
