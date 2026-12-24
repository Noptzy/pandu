import { render } from "@testing-library/react"
import { describe, expect, expectTypeOf, it } from "vitest"
import { Icon } from "../icon.tsx"
import { type IconName, iconShapes } from "../icon-paths.ts"

describe("Icon", () => {
	it("draws a 24 by 24 stroked outline icon at 16 pixels by default", () => {
		const { container } = render(<Icon name="plus" />)
		const svg = container.querySelector("svg")
		expect(svg).toHaveAttribute("viewBox", "0 0 24 24")
		expect(svg).toHaveAttribute("width", "16")
		expect(svg).toHaveAttribute("height", "16")
		expect(svg).toHaveAttribute("fill", "none")
		expect(svg).toHaveAttribute("stroke", "currentColor")
		expect(svg).toHaveAttribute("stroke-width", "1.6")
		expect(svg).toHaveAttribute("stroke-linecap", "round")
		expect(svg).toHaveAttribute("stroke-linejoin", "round")
	})

	it("stays hidden from assistive technology", () => {
		const { container } = render(<Icon name="plus" />)
		expect(container.querySelector("svg")).toHaveAttribute("aria-hidden", "true")
	})

	it("renders the path data of the named symbol", () => {
		const { container } = render(<Icon name="check" />)
		expect(container.querySelector("path")).toHaveAttribute("d", "m5 12 5 5 9-10")
	})

	it("renders circles and rectangles next to paths", () => {
		const alert = render(<Icon name="alert" />).container
		expect(alert.querySelectorAll("circle")).toHaveLength(1)
		expect(alert.querySelectorAll("path")).toHaveLength(1)
		const grid = render(<Icon name="grid" />).container
		expect(grid.querySelectorAll("rect")).toHaveLength(4)
		expect(grid.querySelector("rect")).toHaveAttribute("rx", "2")
	})

	it("accepts a custom size and extra class names", () => {
		const { container } = render(<Icon name="x" size={24} className="text-accent" />)
		const svg = container.querySelector("svg")
		expect(svg).toHaveAttribute("width", "24")
		expect(svg).toHaveAttribute("height", "24")
		expect(svg).toHaveClass("flex-none", "text-accent")
	})

	it("renders every symbol with as many shapes as its definition", () => {
		for (const name of Object.keys(iconShapes) as IconName[]) {
			const { container, unmount } = render(<Icon name={name} />)
			const svg = container.querySelector("svg")
			expect(svg).toHaveAttribute("data-icon", name)
			expect(svg?.children).toHaveLength(iconShapes[name].length)
			unmount()
		}
	})

	it("only accepts names that exist in the prototype", () => {
		expectTypeOf<Parameters<typeof Icon>[0]["name"]>().toEqualTypeOf<IconName>()
		expectTypeOf<"does-not-exist">().not.toExtend<IconName>()
		expectTypeOf<"search-map">().toExtend<IconName>()
	})
})
