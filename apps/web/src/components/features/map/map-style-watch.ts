import type { Map as MapLibreMap } from "maplibre-gl"
import { blankStyle, isDarkMode, STYLE_TIMEOUT_MS, styleFor } from "./map-styles.ts"

const STYLE_FAILURE = /style|fetch|Failed/i

export type StyleHooks = {
	addLayers: () => boolean
	onFallback: () => void
}

export function watchStyle(map: MapLibreMap, hooks: StyleHooks): () => void {
	let dark = isDarkMode()
	let loaded = false
	let fallback = false
	let timer: ReturnType<typeof setTimeout> | undefined

	const switchToFallback = () => {
		if (fallback || loaded) return
		fallback = true
		map.setStyle(blankStyle(), { diff: false })
		hooks.onFallback()
	}
	const armTimeout = () => {
		clearTimeout(timer)
		timer = setTimeout(switchToFallback, STYLE_TIMEOUT_MS)
	}

	armTimeout()
	map.on("style.load", () => {
		clearTimeout(timer)
		if (hooks.addLayers()) loaded = true
	})
	map.on("error", (event) => {
		if (!loaded && STYLE_FAILURE.test(String(event.error?.message ?? ""))) switchToFallback()
	})
	const observer = new MutationObserver(() => {
		if (isDarkMode() === dark) return
		dark = isDarkMode()
		loaded = false
		armTimeout()
		map.setStyle(styleFor(dark, fallback), { diff: false })
	})
	observer.observe(document.documentElement, { attributes: true, attributeFilter: ["class"] })

	return () => {
		clearTimeout(timer)
		observer.disconnect()
	}
}
