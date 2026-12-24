import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { createRef, useState } from "react"
import { describe, expect, it, vi } from "vitest"
import { Textarea } from "../textarea.tsx"

function Controlled() {
	const [value, setValue] = useState("awal")
	return <Textarea label="Tanya" value={value} onChange={setValue} />
}

describe("Textarea", () => {
	it("memberi kotak teks nama dari label yang tersembunyi secara visual", () => {
		render(<Textarea label="Tulis pertanyaan" />)
		const box = screen.getByRole("textbox", { name: "Tulis pertanyaan" })
		expect(box.tagName).toBe("TEXTAREA")
		expect(screen.getByText("Tulis pertanyaan")).toHaveClass("sr-only")
	})

	it("memakai satu baris dan placeholder bila diberikan", () => {
		render(<Textarea label="Tanya" placeholder="Tulis di sini" />)
		const box = screen.getByRole("textbox")
		expect(box).toHaveAttribute("rows", "1")
		expect(box).toHaveAttribute("placeholder", "Tulis di sini")
	})

	it("menerima jumlah baris dan batas panjang", () => {
		render(<Textarea label="Tanya" rows={3} maxLength={10} />)
		const box = screen.getByRole("textbox")
		expect(box).toHaveAttribute("rows", "3")
		expect(box).toHaveAttribute("maxlength", "10")
	})

	it("melaporkan nilai baru saat diketik", async () => {
		const user = userEvent.setup()
		const onChange = vi.fn()
		render(<Textarea label="Tanya" onChange={onChange} />)
		await user.type(screen.getByRole("textbox"), "ab")
		expect(onChange).toHaveBeenLastCalledWith("ab")
	})

	it("bisa dikendalikan dari luar", async () => {
		const user = userEvent.setup()
		render(<Controlled />)
		await user.type(screen.getByRole("textbox"), "!")
		expect(screen.getByRole("textbox")).toHaveValue("awal!")
	})

	it("meneruskan ref ke elemen textarea", () => {
		const ref = createRef<HTMLTextAreaElement>()
		render(<Textarea label="Tanya" textAreaRef={ref} />)
		expect(ref.current).toBe(screen.getByRole("textbox"))
	})

	it("meneruskan penanganan papan ketik dan fokus", async () => {
		const user = userEvent.setup()
		const onKeyDown = vi.fn()
		const onFocus = vi.fn()
		const onBlur = vi.fn()
		render(<Textarea label="Tanya" onKeyDown={onKeyDown} onFocus={onFocus} onBlur={onBlur} />)
		await user.click(screen.getByRole("textbox"))
		await user.keyboard("{Enter}")
		await user.tab()
		expect(onFocus).toHaveBeenCalledTimes(1)
		expect(onKeyDown).toHaveBeenCalledWith(expect.objectContaining({ key: "Enter" }))
		expect(onBlur).toHaveBeenCalledTimes(1)
	})

	it("tidak bisa diisi saat dinonaktifkan", async () => {
		const user = userEvent.setup()
		render(<Textarea label="Tanya" isDisabled />)
		const box = screen.getByRole("textbox")
		expect(box).toBeDisabled()
		await user.type(box, "x")
		expect(box).toHaveValue("")
	})

	it("menambahkan kelas ke textarea tanpa menghilangkan dasar tanpa garis", () => {
		render(<Textarea label="Tanya" className="min-h-11" />)
		expect(screen.getByRole("textbox")).toHaveClass("min-h-11", "border-0", "bg-transparent")
	})
})
