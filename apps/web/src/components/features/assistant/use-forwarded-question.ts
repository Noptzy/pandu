import { useEffect, useRef } from "react"

export function useForwardedQuestion(
	forwarded: string | undefined,
	ask: (text: string) => boolean,
	onTaken: (() => void) | undefined,
): void {
	const handled = useRef<string | null>(null)
	const latest = useRef({ ask, onTaken })

	useEffect(() => {
		latest.current = { ask, onTaken }
	})

	useEffect(() => {
		if (forwarded === undefined) {
			handled.current = null
			return
		}
		if (handled.current === forwarded) return
		handled.current = forwarded
		latest.current.ask(forwarded)
		latest.current.onTaken?.()
	}, [forwarded])
}
