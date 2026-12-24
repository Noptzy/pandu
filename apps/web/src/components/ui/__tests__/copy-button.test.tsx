import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it } from "vitest"
import { CopyButton } from "../copy-button.tsx"

describe("CopyButton", () => {
	it("menyalin teks dan mengumumkan hasilnya", async () => {
		const user = userEvent.setup()
		render(<CopyButton text="Coblong unggul" label="Salin jawaban" />)
		expect(screen.getByRole("status")).toBeEmptyDOMElement()
		await user.click(screen.getByRole("button", { name: "Salin jawaban" }))
		expect(await navigator.clipboard.readText()).toBe("Coblong unggul")
		expect(screen.getByRole("status")).toHaveTextContent("Tersalin")
	})
})
