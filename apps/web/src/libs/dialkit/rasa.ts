import type { DialConfig } from "dialkit/vanilla"

export const RASA = {
	orb: {
		tubuh: { type: "color", default: "#5c3256", allowGradient: false },
		tepi: { type: "color", default: "#ece0f0", allowGradient: false },
		mata: { type: "color", default: "#2a1027", allowGradient: false },
		aliran: [0.6, 0, 1.5, 0.01],
		seimbang: [0.62, 0, 1, 0.01],
	},
} satisfies DialConfig

type Defaults<T> = T extends readonly [infer D, ...unknown[]]
	? D
	: T extends { default: infer D }
		? D
		: { -readonly [K in keyof T]: Defaults<T[K]> }

export type Rasa = Defaults<typeof RASA>

function isDefaultHolder(node: object): node is { default: unknown } {
	return "default" in node
}

export function defaultsOf<T>(node: T): Defaults<T> {
	if (Array.isArray(node)) return node[0]
	if (node !== null && typeof node === "object") {
		if (isDefaultHolder(node)) return node.default as Defaults<T>
		const entries = Object.entries(node).map(([key, value]) => [key, defaultsOf(value)])
		return Object.fromEntries(entries) as Defaults<T>
	}
	return node as Defaults<T>
}

export const RASA_DEFAULTS: Rasa = defaultsOf(RASA)
