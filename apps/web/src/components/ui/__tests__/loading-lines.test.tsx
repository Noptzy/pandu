import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { LoadingLines } from "../loading-lines.tsx"

describe("LoadingLines", () => {
	it("mengumumkan apa yang dimuat dan menyembunyikan garis hiasan", () => {
		render(<LoadingLines label="Memuat menu" />)
		const status = screen.getByRole("status")
		expect(status).toHaveTextContent("Memuat menu")
		expect(status.querySelectorAll("[aria-hidden='true']")).toHaveLength(5)
	})
})
