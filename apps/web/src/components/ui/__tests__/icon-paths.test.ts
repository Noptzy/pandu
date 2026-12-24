import { describe, expect, it } from "vitest"
import { type IconName, iconShapes, shapeKey } from "../icon-paths.ts"

const designNames = [
	"alert",
	"arrow",
	"arrow-up-right",
	"bell",
	"bookmark",
	"bowl",
	"bread",
	"burger",
	"cal",
	"calc",
	"chart",
	"chat",
	"check",
	"clip",
	"clock",
	"coffee",
	"cols",
	"cookie",
	"copy",
	"cup",
	"delivery",
	"down",
	"download",
	"drink",
	"edit",
	"eye",
	"eye-off",
	"file",
	"filter",
	"gear",
	"grid",
	"help",
	"home",
	"info",
	"layers",
	"left",
	"lock",
	"logout",
	"map",
	"menu",
	"moon",
	"ok",
	"panel",
	"play",
	"plus",
	"pot",
	"refresh",
	"right",
	"scale",
	"search",
	"search-map",
	"send",
	"send-right",
	"sliders",
	"sort",
	"spark",
	"store",
	"sun",
	"trash",
	"upload",
	"x",
]

const names = Object.keys(iconShapes) as IconName[]

describe("iconShapes", () => {
	it("covers every symbol of the design and nothing else", () => {
		expect([...names].sort()).toEqual([...designNames].sort())
	})

	it("gives every icon at least one shape", () => {
		for (const name of names) {
			expect(iconShapes[name].length).toBeGreaterThan(0)
		}
	})

	it("never leaves a shape attribute empty or undefined", () => {
		for (const name of names) {
			for (const shape of iconShapes[name]) {
				for (const value of Object.values(shape.attrs)) {
					expect(String(value)).not.toBe("")
					expect(String(value)).not.toContain("undefined")
					expect(String(value)).not.toContain("NaN")
				}
			}
		}
	})

	it("gives every shape inside one icon a unique key", () => {
		for (const name of names) {
			const keys = iconShapes[name].map(shapeKey)
			expect(new Set(keys).size).toBe(keys.length)
		}
	})

	it("keeps the two prototype meanings of send and arrow apart", () => {
		expect(iconShapes.send).not.toEqual(iconShapes["send-right"])
		expect(iconShapes.arrow).not.toEqual(iconShapes["arrow-up-right"])
	})
})

describe("shapeKey", () => {
	it("joins the tag and the attribute values", () => {
		expect(shapeKey({ tag: "circle", attrs: { cx: 12, cy: 12, r: 3 } })).toBe("circle:12,12,3")
	})

	it("separates two shapes with the same tag but different attributes", () => {
		const first = shapeKey({ tag: "path", attrs: { d: "M0 0" } })
		const second = shapeKey({ tag: "path", attrs: { d: "M1 1" } })
		expect(first).not.toBe(second)
	})
})
