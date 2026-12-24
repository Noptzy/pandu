import { act, render, screen } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { OrbFace } from "../orb-face.tsx"
import { ORB_STATES } from "../orb-types.ts"
import { installFakeFrames } from "./fake-frames.ts"
import { stubReducedMotion } from "./fake-observers.ts"
import { createFakeGl, stubWebgl } from "./fake-webgl.ts"

const root = document.documentElement

function eyeRects(container: HTMLElement) {
	return [...container.querySelectorAll("rect")]
}

beforeEach(() => {
	installFakeFrames()
	root.removeAttribute("style")
	root.classList.remove("dark")
})

afterEach(() => {
	vi.restoreAllMocks()
	vi.unstubAllGlobals()
	root.removeAttribute("style")
	root.classList.remove("dark")
})

describe("OrbFace", () => {
	it("is hidden from assistive technology without a label", () => {
		stubWebgl(createFakeGl())
		const { container } = render(<OrbFace />)
		expect(container.firstElementChild).toHaveAttribute("aria-hidden", "true")
		expect(screen.queryByRole("img")).toBeNull()
	})

	it("is announced as an image with a label", () => {
		stubWebgl(createFakeGl())
		render(<OrbFace label="Asisten PANDU" />)
		expect(screen.getByRole("img", { name: "Asisten PANDU" })).toBeInTheDocument()
	})

	it("takes its size and extra class names", () => {
		stubWebgl(createFakeGl())
		const { container } = render(<OrbFace size={76} className="mt-1" />)
		const host = container.firstElementChild as HTMLElement
		expect(host.style.width).toBe("76px")
		expect(host.style.height).toBe("76px")
		expect(host).toHaveClass("relative", "mt-1")
	})

	it("draws two eyes in the neutral shape", () => {
		stubWebgl(createFakeGl())
		const { container } = render(<OrbFace />)
		const rects = eyeRects(container)
		expect(rects).toHaveLength(2)
		expect(rects[0]).toHaveAttribute("x", "28.5")
		expect(rects[1]).toHaveAttribute("x", "60.5")
		expect(rects[0]).toHaveAttribute("height", "26")
	})

	it("changes the eyes for every state and stays finite", () => {
		stubWebgl(createFakeGl())
		const { container, rerender } = render(<OrbFace state="idle" />)
		const shapes = new Set<string>()
		for (const state of ORB_STATES) {
			rerender(<OrbFace state={state} />)
			const [left] = eyeRects(container)
			shapes.add(`${left?.getAttribute("height")}|${left?.getAttribute("transform")}`)
			expect(Number(left?.getAttribute("y"))).not.toBeNaN()
		}
		expect(shapes.size).toBe(ORB_STATES.length - 1)
	})

	it("renders the WebGL canvas next to the fallback sphere", () => {
		stubWebgl(createFakeGl())
		const { container } = render(<OrbFace />)
		expect(container.querySelector("canvas")).not.toBeNull()
		expect(container.querySelector("[style*='radial-gradient']")).not.toBeNull()
	})

	it("drops the canvas and keeps the fallback when WebGL is unavailable", () => {
		stubWebgl(null)
		const { container } = render(<OrbFace />)
		expect(container.querySelector("canvas")).toBeNull()
		expect(container.querySelector("[style*='radial-gradient']")).not.toBeNull()
		expect(eyeRects(container)).toHaveLength(2)
	})

	it("renders in a bare test environment without any browser extras", () => {
		stubWebgl(null)
		vi.stubGlobal("matchMedia", undefined)
		const { container, unmount } = render(<OrbFace state="thinking" />)
		expect(eyeRects(container)).toHaveLength(2)
		expect(() => unmount()).not.toThrow()
	})

	it("uses the eye color from the page and follows theme changes", async () => {
		stubWebgl(createFakeGl())
		root.style.setProperty("--orb-feature", "#112233")
		const { container } = render(<OrbFace />)
		expect(eyeRects(container)[0]).toHaveAttribute("fill", "#112233")
		await act(async () => {
			root.style.setProperty("--orb-feature", "#c4a0c8")
			root.classList.add("dark")
		})
		expect(eyeRects(container)[0]).toHaveAttribute("fill", "#c4a0c8")
	})

	it("lets the caller choose colors", () => {
		stubWebgl(createFakeGl())
		const { container } = render(
			<OrbFace colors={{ feature: "#000000", body: "#111111", edge: "#222222" }} />,
		)
		expect(eyeRects(container)[0]).toHaveAttribute("fill", "#000000")
		expect(container.innerHTML).toContain(
			"radial-gradient(circle at 34% 30%, rgb(34, 34, 34), rgb(17, 17, 17) 72%)",
		)
	})

	it("shows a still orb for visitors who prefer reduced motion", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		stubReducedMotion(true)
		render(<OrbFace state="done" />)
		expect(gl.drawArrays).toHaveBeenCalledTimes(1)
	})

	it("releases the WebGL program on unmount", () => {
		const gl = createFakeGl()
		stubWebgl(gl)
		render(<OrbFace />).unmount()
		expect(gl.deleteProgram).toHaveBeenCalledTimes(1)
	})
})
