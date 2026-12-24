import { render } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { LayerSwatch } from "../layer-swatch.tsx"

describe("LayerSwatch", () => {
	it.each([
		["kafe", "bg-cat-kafe"],
		["resto", "bg-cat-resto"],
		["kudapan", "bg-cat-kudapan"],
		["ring", "border-gen-ring"],
	] as const)("memakai token warna untuk %s", (kind, expected) => {
		const { container } = render(<LayerSwatch kind={kind} />)
		expect(container.firstElementChild).toHaveClass(expected)
		expect(container.firstElementChild).toHaveAttribute("aria-hidden", "true")
	})
})
