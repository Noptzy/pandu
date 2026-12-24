import type { StyleSpecification } from "maplibre-gl"
import type { Position } from "./map-types.ts"

export const STYLE_URLS = {
	light: "https://tiles.openfreemap.org/styles/positron",
	dark: "https://tiles.openfreemap.org/styles/dark",
} as const

export const STYLE_TIMEOUT_MS = 7000
export const MAP_CENTER: Position = [107.632, -6.92]
export const HOME_BOUNDS: [Position, Position] = [
	[107.545, -6.97],
	[107.74, -6.837],
]
export const MAP_ATTRIBUTION = "© kontributor OpenStreetMap, Overture Maps, OpenFreeMap"

export type MapTokens = {
	scores: [string, string, string, string, string]
	text: string
	surface: string
	background: string
	genRing: string
	kafe: string
	kafeLine: string
	resto: string
	restoLine: string
	kudapan: string
	kudapanLine: string
}

export function readToken(name: string): string {
	return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

export function isDarkMode(): boolean {
	return document.documentElement.classList.contains("dark")
}

export function readMapTokens(read: (name: string) => string = readToken): MapTokens {
	return {
		scores: [
			read("--score-0"),
			read("--score-1"),
			read("--score-2"),
			read("--score-3"),
			read("--score-4"),
		],
		text: read("--text"),
		surface: read("--surface"),
		background: read("--background"),
		genRing: read("--gen-ring"),
		kafe: read("--cat-kafe"),
		kafeLine: read("--cat-kafe-line"),
		resto: read("--cat-resto"),
		restoLine: read("--cat-resto-line"),
		kudapan: read("--cat-kudapan"),
		kudapanLine: read("--cat-kudapan-line"),
	}
}

export function blankStyle(background: string = readToken("--background")): StyleSpecification {
	return {
		version: 8,
		sources: {},
		layers: [{ id: "bg", type: "background", paint: { "background-color": background } }],
	}
}

export function styleFor(dark: boolean, fallback: boolean): string | StyleSpecification {
	if (fallback) return blankStyle()
	return dark ? STYLE_URLS.dark : STYLE_URLS.light
}
