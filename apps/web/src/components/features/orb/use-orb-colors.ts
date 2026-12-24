import { useMemo, useSyncExternalStore } from "react"
import { applyColorOverrides, readOrbColors, sameOrbColors } from "./orb-color.ts"
import type { OrbColors } from "./orb-types.ts"

const OBSERVED_ATTRIBUTES = ["class", "data-theme", "style"]

let cached: OrbColors | null = null

function readRootVariable(name: string): string {
	return getComputedStyle(document.documentElement).getPropertyValue(name)
}

function subscribe(listener: () => void) {
	const observer = new MutationObserver(listener)
	observer.observe(document.documentElement, {
		attributes: true,
		attributeFilter: OBSERVED_ATTRIBUTES,
	})
	return () => observer.disconnect()
}

function readThemeColors(): OrbColors {
	const next = readOrbColors(readRootVariable)
	if (cached && sameOrbColors(cached, next)) return cached
	cached = next
	return next
}

function readThemeColorsOnServer(): OrbColors {
	return readOrbColors(() => "")
}

export function useOrbColors(overrides?: Partial<OrbColors>): OrbColors {
	const theme = useSyncExternalStore(subscribe, readThemeColors, readThemeColorsOnServer)
	const body = overrides?.body
	const edge = overrides?.edge
	const feature = overrides?.feature
	return useMemo(
		() => applyColorOverrides(theme, { body, edge, feature }),
		[theme, body, edge, feature],
	)
}
