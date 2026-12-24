import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { ListBox, ListBoxItem } from "../list-box.tsx"

type HarnessProps = {
	onSelect?: (key: string | number) => void
	onHoverChange?: (hovering: boolean) => void
	selectedKey?: number | null
	highlighted?: number
	count?: number
}

function Harness(props: HarnessProps) {
	const rows = Array.from({ length: props.count ?? 3 }, (_, id) => ({ id, key: `baris-${id}` }))
	return (
		<ListBox label="Daftar uji" selectedKey={props.selectedKey} onSelect={props.onSelect}>
			{rows.map(({ id, key }) => (
				<ListBoxItem
					key={key}
					id={id}
					textValue={`Baris ${id}`}
					label={`Label baris ${id}`}
					highlighted={props.highlighted === id}
					onHoverChange={props.onHoverChange}
				>
					Baris {id}
				</ListBoxItem>
			))}
		</ListBox>
	)
}

describe("ListBox", () => {
	it("menjadi listbox bernama berisi opsi dengan label bacaan", () => {
		render(<Harness />)
		expect(screen.getByRole("listbox", { name: "Daftar uji" })).toBeInTheDocument()
		expect(screen.getAllByRole("option")).toHaveLength(3)
		expect(screen.getByRole("option", { name: "Label baris 1" })).toBeInTheDocument()
	})

	it("menandai opsi terpilih dengan aria-selected dan opsi lain sebagai tidak terpilih", () => {
		render(<Harness selectedKey={1} />)
		expect(screen.getByRole("option", { name: "Label baris 1" })).toHaveAttribute(
			"aria-selected",
			"true",
		)
		expect(screen.getByRole("option", { name: "Label baris 0" })).toHaveAttribute(
			"aria-selected",
			"false",
		)
		expect(screen.getByRole("option", { name: "Label baris 2" })).toHaveAttribute(
			"aria-selected",
			"false",
		)
	})

	it("menerima kunci 0 sebagai pilihan sah", () => {
		render(<Harness selectedKey={0} />)
		expect(screen.getByRole("option", { name: "Label baris 0" })).toHaveAttribute(
			"aria-selected",
			"true",
		)
	})

	it("tanpa pilihan, tidak ada opsi yang terpilih", () => {
		render(<Harness selectedKey={null} />)
		for (const option of screen.getAllByRole("option")) {
			expect(option).toHaveAttribute("aria-selected", "false")
		}
	})

	it("memberi tahu kunci baris yang dipilih saat diklik, termasuk kunci 0", async () => {
		const onSelect = vi.fn()
		render(<Harness onSelect={onSelect} />)
		await userEvent.click(screen.getByRole("option", { name: "Label baris 0" }))
		expect(onSelect).toHaveBeenCalledWith(0)
	})

	it("memberi tahu kunci yang sama lagi saat baris terpilih diklik ulang", async () => {
		const onSelect = vi.fn()
		render(<Harness onSelect={onSelect} selectedKey={2} />)
		await userEvent.click(screen.getByRole("option", { name: "Label baris 2" }))
		expect(onSelect).toHaveBeenCalledTimes(1)
		expect(onSelect).toHaveBeenCalledWith(2)
	})

	it("memberi tahu lagi saat baris yang sama diklik dua kali tanpa pilihan terkontrol", async () => {
		const onSelect = vi.fn()
		render(<Harness onSelect={onSelect} />)
		const row = screen.getByRole("option", { name: "Label baris 2" })
		await userEvent.click(row)
		await userEvent.click(row)
		expect(onSelect).toHaveBeenCalledTimes(2)
	})

	it("bisa dijelajahi dengan Tab, panah, dan Enter", async () => {
		const onSelect = vi.fn()
		const user = userEvent.setup()
		render(<Harness onSelect={onSelect} />)
		await user.tab()
		expect(screen.getByRole("listbox").contains(document.activeElement)).toBe(true)
		await user.keyboard("{ArrowDown}{ArrowDown}{Enter}")
		expect(onSelect).toHaveBeenLastCalledWith(2)
		await user.keyboard("{ArrowUp}{Enter}")
		expect(onSelect).toHaveBeenLastCalledWith(1)
	})

	it("tidak error bila tidak diberi penangan", async () => {
		render(<Harness />)
		await userEvent.click(screen.getByRole("option", { name: "Label baris 1" }))
		expect(screen.getAllByRole("option")).toHaveLength(3)
	})

	it("memberi tanda pada baris yang disorot, bukan yang lain", () => {
		render(<Harness highlighted={2} />)
		expect(screen.getByRole("option", { name: "Label baris 2" })).toHaveAttribute(
			"data-highlighted",
			"true",
		)
		expect(screen.getByRole("option", { name: "Label baris 0" })).not.toHaveAttribute(
			"data-highlighted",
		)
	})

	it("melaporkan hover masuk dan keluar", async () => {
		const onHoverChange = vi.fn()
		const user = userEvent.setup()
		render(<Harness onSelect={vi.fn()} onHoverChange={onHoverChange} />)
		await user.hover(screen.getByRole("option", { name: "Label baris 0" }))
		expect(onHoverChange).toHaveBeenLastCalledWith(true)
		await user.unhover(screen.getByRole("option", { name: "Label baris 0" }))
		expect(onHoverChange).toHaveBeenLastCalledWith(false)
	})

	it("menggabungkan className tambahan pada daftar dan baris", () => {
		render(
			<ListBox label="Uji" className="px-2">
				<ListBoxItem id="a" textValue="A" className="py-2">
					A
				</ListBoxItem>
			</ListBox>,
		)
		expect(screen.getByRole("listbox")).toHaveClass("grid", "px-2")
		expect(screen.getByRole("option")).toHaveClass("rounded-[12px]", "py-2")
	})

	it("menangani 500 baris tanpa macet dan satu baris tunggal", () => {
		const view = render(<Harness count={500} selectedKey={499} />)
		expect(screen.getAllByRole("option")).toHaveLength(500)
		view.unmount()
		render(<Harness count={1} />)
		expect(screen.getAllByRole("option")).toHaveLength(1)
	})
})
