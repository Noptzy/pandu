import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { FilePicker } from "../file-picker.tsx"

const input = () => {
	const found = document.querySelector<HTMLInputElement>('input[type="file"]')
	if (!found) throw new Error("isian file tidak ada")
	return found
}

describe("FilePicker", () => {
	it("meneruskan file pertama dan membatasi jenisnya", async () => {
		const onPick = vi.fn()
		render(
			<FilePicker accept={[".csv"]} onPick={onPick}>
				Pilih file
			</FilePicker>,
		)
		expect(screen.getByRole("button", { name: "Pilih file" })).toBeInTheDocument()
		expect(input()).toHaveAttribute("accept", ".csv")
		const file = new File(["a"], "a.csv")
		await userEvent.upload(input(), file)
		expect(onPick).toHaveBeenCalledWith(file)
	})

	it("diam saat tidak ada file yang dipilih", async () => {
		const onPick = vi.fn()
		render(<FilePicker accept={[".csv"]} onPick={onPick} />)
		await userEvent.upload(input(), [])
		expect(onPick).not.toHaveBeenCalled()
	})
})
