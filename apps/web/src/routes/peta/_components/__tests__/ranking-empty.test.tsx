import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { RankingEmpty } from "../ranking-empty.tsx"

function setup(canClear: boolean) {
	const onClear = vi.fn()
	render(
		<RankingEmpty
			view={{ title: "Tidak ada kecamatan yang cocok: “zzz”", hint: "Periksa ejaannya.", canClear }}
			clearLabel="Hapus pencarian"
			onClear={onClear}
		/>,
	)
	return onClear
}

describe("RankingEmpty", () => {
	it("menjelaskan apa yang terjadi dan apa yang bisa dilakukan", () => {
		setup(true)
		expect(screen.getByRole("status")).toHaveTextContent("Tidak ada kecamatan yang cocok: “zzz”")
		expect(screen.getByText("Periksa ejaannya.")).toBeVisible()
	})

	it("menghapus pencarian lewat tombol", async () => {
		const onClear = setup(true)
		await userEvent.click(screen.getByRole("button", { name: "Hapus pencarian" }))
		expect(onClear).toHaveBeenCalledTimes(1)
	})

	it("menyembunyikan tombol bila tidak ada yang bisa dihapus", () => {
		setup(false)
		expect(screen.queryByRole("button")).toBeNull()
	})

	it("membungkus teks panjang tanpa meluap", () => {
		setup(true)
		expect(screen.getByRole("status")).toHaveClass("[overflow-wrap:anywhere]")
	})
})
