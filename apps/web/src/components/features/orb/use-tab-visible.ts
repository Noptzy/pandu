import { useSyncExternalStore } from "react"

function subscribe(listener: () => void) {
	document.addEventListener("visibilitychange", listener)
	return () => document.removeEventListener("visibilitychange", listener)
}

function readVisible() {
	return document.visibilityState !== "hidden"
}

function readVisibleOnServer() {
	return true
}

export function useTabVisible(): boolean {
	return useSyncExternalStore(subscribe, readVisible, readVisibleOnServer)
}
