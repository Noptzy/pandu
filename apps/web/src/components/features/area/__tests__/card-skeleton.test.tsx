import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { CardSkeleton } from "../card-skeleton.tsx"

describe("CardSkeleton", () => {
	it("memberi tahu bahwa isi sedang dimuat dan menjaga tata letak", () => {
		const { container } = render(<CardSkeleton label="Memuat rincian kecamatan" />)
		const status = screen.getByRole("status", { name: "Memuat rincian kecamatan" })
		expect(status).toHaveAttribute("aria-busy", "true")
		expect(container.querySelectorAll("[aria-hidden='true']").length).toBeGreaterThan(5)
	})
})
