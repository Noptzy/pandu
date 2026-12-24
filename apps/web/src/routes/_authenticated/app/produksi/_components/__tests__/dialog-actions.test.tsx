import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { DialogActions } from "../dialog-actions.tsx"

describe("DialogActions", () => {
	it("menampilkan tombol apa adanya", () => {
		render(
			<DialogActions>
				<button type="button">Batal</button>
			</DialogActions>,
		)
		expect(screen.getByRole("button", { name: "Batal" })).toBeInTheDocument()
	})
})
