import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { SwitchLine } from "../switch-line.tsx"

describe("SwitchLine", () => {
	it("menampilkan kalimat dan tautannya", () => {
		render(
			<SwitchLine>
				Belum punya akun? <a href="/daftar">Daftar gratis</a>
			</SwitchLine>,
		)
		expect(screen.getByText(/Belum punya akun/)).toHaveClass("mt-6")
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toBeInTheDocument()
	})
})
