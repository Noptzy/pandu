import { useSyncExternalStore } from "react"

const QUERY = "(prefers-reduced-motion: reduce)"

function mediaQuery(): MediaQueryList | null {
	return typeof window.matchMedia === "function" ? window.matchMedia(QUERY) : null
}

function subscribe(listener: () => void) {
	const query = mediaQuery()
	if (!query) return () => {}
	query.addEventListener("change", listener)
	return () => query.removeEventListener("change", listener)
}

function readReduced() {
	return mediaQuery()?.matches ?? false
}

function readReducedOnServer() {
	return false
}

export function useReducedMotion(): boolean {
	return useSyncExternalStore(subscribe, readReduced, readReducedOnServer)
}
