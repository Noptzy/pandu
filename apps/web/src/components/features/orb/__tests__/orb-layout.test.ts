import { describe, expect, it } from "vitest"
import {
	cssSize,
	DEFAULT_ORB_SIZE,
	fallbackBackground,
	orbGeometry,
	orbRootProps,
} from "../orb-layout.ts"

describe("cssSize", () => {
	it("turns numbers into pixels and keeps strings", () => {
		expect(cssSize(64)).toBe("64px")
		expect(cssSize("3rem")).toBe("3rem")
		expect(cssSize(0)).toBe("0px")
	})
})

describe("orbGeometry", () => {
	it("sizes the host and over-sizes the body so the sphere spans 96 percent", () => {
		const { host, body } = orbGeometry(76)
		expect(host).toEqual({ width: "76px", height: "76px" })
		const span = (96 / 100 / 0.86) * 100
		expect(body.width).toBe(`${span}%`)
		expect(body.height).toBe(`${span}%`)
		expect(body.left).toBe(`${(100 - span) / 2}%`)
		expect(body.top).toBe(body.left)
	})

	it("keeps the default size at 64 pixels", () => {
		expect(DEFAULT_ORB_SIZE).toBe(64)
	})

	it("passes string sizes straight through", () => {
		expect(orbGeometry("100%").host).toEqual({ width: "100%", height: "100%" })
	})
})

describe("fallbackBackground", () => {
	it("builds the radial gradient of the prototype", () => {
		expect(fallbackBackground({ body: "#5c3256", edge: "#ece0f0", feature: "#2a1027" })).toBe(
			"radial-gradient(circle at 34% 30%, #ece0f0, #5c3256 72%)",
		)
	})
})

describe("orbRootProps", () => {
	it("exposes the orb as an image when it has a label", () => {
		expect(orbRootProps("Asisten PANDU")).toEqual({ role: "img", "aria-label": "Asisten PANDU" })
	})

	it("hides a decorative orb from assistive technology", () => {
		expect(orbRootProps()).toEqual({ "aria-hidden": true })
		expect(orbRootProps("")).toEqual({ "aria-hidden": true })
	})
})
