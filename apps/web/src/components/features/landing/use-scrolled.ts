import { useSyncExternalStore } from "react"

export const NAV_SCROLL_THRESHOLD_PX = 24

function subscribe(notify: () => void): () => void {
	window.addEventListener("scroll", notify, { passive: true })
	return () => window.removeEventListener("scroll", notify)
}

const isScrolled = () => window.scrollY > NAV_SCROLL_THRESHOLD_PX

export function useScrolled(): boolean {
	return useSyncExternalStore(subscribe, isScrolled)
}
