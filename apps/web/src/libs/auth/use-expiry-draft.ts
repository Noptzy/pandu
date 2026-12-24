import { useQueryClient } from "@tanstack/react-query"
import { useEffect, useRef, useState } from "react"
import { dropDraft, peekDraft, watchDraft } from "./form-drafts.ts"
import { knownUserId } from "./session-state.ts"

export function useRestoredDraft<T>(name: string): T | undefined {
	const userId = knownUserId(useQueryClient())
	const [restored] = useState(() => peekDraft<T>(userId, name))
	useEffect(() => {
		dropDraft(userId, name)
	}, [userId, name])
	return restored
}

export function useKeepDraft(name: string, read: () => unknown): void {
	const latest = useRef(read)
	useEffect(() => {
		latest.current = read
	})
	useEffect(() => watchDraft(name, () => latest.current()), [name])
}
