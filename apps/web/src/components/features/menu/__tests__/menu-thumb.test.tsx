import { render } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { MenuThumb } from "../menu-thumb.tsx"

describe("MenuThumb", () => {
	it("memakai foto yang cocok sebagai hiasan", () => {
		const { container } = render(<MenuThumb name="Seblak" icon="bowl" size="lg" />)
		const photo = container.querySelector("img")
		expect(photo).toHaveAttribute("src", "/menu/seblak.webp")
		expect(photo).toHaveAttribute("alt", "")
		expect(photo).toHaveClass("size-14")
	})

	it("memakai ikon bila fotonya tidak ada", () => {
		const { container } = render(<MenuThumb name="Tahu" icon="bowl" isMuted />)
		expect(container.querySelector("img")).toBeNull()
		expect(container.firstElementChild).toHaveClass("grid", "opacity-70")
		expect(container.querySelector("svg[data-icon='bowl']")).not.toBeNull()
	})
})
