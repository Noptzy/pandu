import { useCallback, useEffect, useSyncExternalStore } from "react"

const STORAGE_KEY = "pandu-tema"
const SYSTEM_DARK_QUERY = "(prefers-color-scheme: dark)"

const listeners = new Set<() => void>()

function readStoredChoice(): "gelap" | "terang" | null {
	try {
		const stored = localStorage.getItem(STORAGE_KEY)
		return stored === "gelap" || stored === "terang" ? stored : null
	} catch {
		return null
	}
}

function storeChoice(dark: boolean) {
	try {
		localStorage.setItem(STORAGE_KEY, dark ? "gelap" : "terang")
	} catch {
		return
	}
}

function readDark() {
	return document.documentElement.classList.contains("dark")
}

function applyTheme(dark: boolean, remember: boolean) {
	const root = document.documentElement
	root.classList.toggle("dark", dark)
	root.setAttribute("data-theme", dark ? "dark" : "light")
	if (remember) storeChoice(dark)
	for (const listener of listeners) listener()
}

function subscribe(listener: () => void) {
	listeners.add(listener)
	return () => {
		listeners.delete(listener)
	}
}

function readDarkOnServer() {
	return false
}

export function useTheme() {
	const dark = useSyncExternalStore(subscribe, readDark, readDarkOnServer)

	useEffect(() => {
		const query = window.matchMedia(SYSTEM_DARK_QUERY)
		const followSystem = (event: MediaQueryListEvent) => {
			if (readStoredChoice() === null) applyTheme(event.matches, false)
		}
		query.addEventListener("change", followSystem)
		return () => query.removeEventListener("change", followSystem)
	}, [])

	const toggle = useCallback(() => applyTheme(!readDark(), true), [])

	return { dark, toggle }
}
