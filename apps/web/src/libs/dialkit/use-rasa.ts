import { useSelector } from "@tanstack/react-store"
import { useEffect } from "react"
import type { Rasa } from "./rasa.ts"
import { rasaStore } from "./rasa-store.ts"

export function useRasa(): Rasa {
	const rasa = useSelector(rasaStore, (state) => state)

	useEffect(() => {
		if (import.meta.env.MODE !== "development") return undefined
		let stop: (() => void) | undefined
		let cancelled = false
		import("./rasa-dialkit.ts").then((panel) => {
			if (!cancelled) stop = panel.mountRasaDialKit()
		})
		return () => {
			cancelled = true
			stop?.()
		}
	}, [])

	return rasa
}
