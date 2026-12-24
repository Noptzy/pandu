import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { beforeEach, describe, expect, it } from "vitest"
import { LeftPanel } from "../left-panel.tsx"

beforeEach(() => mapActions.reset())

function setup() {
	render(
		<LeftPanel assistant={<p>isi asisten</p>}>
			<p>isi daftar</p>
		</LeftPanel>,
	)
	return userEvent.setup()
}

describe("LeftPanel", () => {
	it("menjadi wilayah bernama dengan tab daftar terpilih lebih dulu", () => {
		setup()
		expect(screen.getByRole("complementary", { name: "Jelajah kecamatan" })).toBeVisible()
		expect(screen.getByRole("tablist", { name: "Isi panel" })).toBeVisible()
		expect(screen.getByRole("tab", { name: "Daftar kecamatan" })).toHaveAttribute(
			"aria-selected",
			"true",
		)
		expect(screen.getByRole("tabpanel")).toHaveTextContent("isi daftar")
		expect(screen.queryByText("isi asisten")).toBeNull()
	})

	it("berpindah ke Tanya asisten dan menyimpan pilihannya", async () => {
		const user = setup()
		await user.click(screen.getByRole("tab", { name: "Tanya asisten" }))
		expect(screen.getByRole("tabpanel")).toHaveTextContent("isi asisten")
		expect(mapStore.get().tab).toBe("asisten")
		await user.click(screen.getByRole("tab", { name: "Daftar kecamatan" }))
		expect(mapStore.get().tab).toBe("jelajah")
	})

	it("menyediakan tombol perbesar panel untuk HP yang berganti label dan status", async () => {
		const user = setup()
		const toggle = screen.getByRole("button", { name: "Perbesar panel" })
		expect(toggle).toHaveAttribute("aria-expanded", "false")
		await user.click(toggle)
		expect(mapStore.get().listExpanded).toBe(true)
		expect(screen.getByRole("button", { name: "Perkecil panel" })).toHaveAttribute(
			"aria-expanded",
			"true",
		)
	})

	it("memperbesar tinggi lembar bawah saat diperluas", async () => {
		const user = setup()
		const frame = screen.getByRole("complementary", { name: "Jelajah kecamatan" })
		expect(frame.classList.contains("max-[900px]:h-[42dvh]")).toBe(true)
		await user.click(screen.getByRole("button", { name: "Perbesar panel" }))
		expect(frame.classList.contains("max-[900px]:h-[82dvh]")).toBe(true)
	})

	it("bisa dioperasikan dengan papan ketik: tab, panah, lalu tombol perbesar", async () => {
		const user = setup()
		await user.tab()
		expect(screen.getByRole("tab", { name: "Daftar kecamatan" })).toHaveFocus()
		await user.keyboard("{ArrowRight}")
		expect(screen.getByRole("tab", { name: "Tanya asisten" })).toHaveFocus()
		expect(mapStore.get()).toMatchObject({ tab: "asisten", listExpanded: true })
		await user.tab()
		expect(screen.getByRole("button", { name: "Perkecil panel" })).toHaveFocus()
		await user.keyboard("{Enter}")
		expect(mapStore.get().listExpanded).toBe(false)
	})
})
