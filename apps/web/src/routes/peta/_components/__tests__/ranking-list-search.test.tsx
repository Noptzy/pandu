import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { AREA_PROFILE, areaListQueryOptions } from "@web/libs/api"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { RankingList } from "../ranking-list.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

const scrollIntoView = vi.fn()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi()
	scrollIntoView.mockClear()
	Element.prototype.scrollIntoView = scrollIntoView
})

function setup(count?: number, overrides?: Parameters<typeof createPetaWrapper>[1]) {
	const { wrapper, queryClient } = createPetaWrapper(count, overrides)
	const view = render(<RankingList />, { wrapper })
	return { queryClient, user: userEvent.setup(), rerender: () => view.rerender(<RankingList />) }
}

function options() {
	return screen.queryAllByRole("option")
}

describe("RankingList pencarian", () => {
	it("menyaring saat mengetik tanpa beda huruf besar kecil", async () => {
		const { user } = setup()
		await user.type(screen.getByRole("textbox", { name: "Cari kecamatan" }), "  cOBl")
		expect(options().map((option) => option.textContent)).toEqual([
			expect.stringContaining("Coblong"),
		])
	})

	it("menampilkan keadaan kosong ramah dengan tombol hapus pencarian", async () => {
		const { user } = setup()
		await user.type(screen.getByRole("textbox", { name: "Cari kecamatan" }), "zzz")
		expect(options()).toHaveLength(0)
		expect(screen.getByRole("status")).toHaveTextContent("Tidak ada kecamatan yang cocok: “zzz”")
		await user.click(screen.getByRole("button", { name: "Hapus pencarian" }))
		expect(options()).toHaveLength(30)
		expect(screen.getByRole("textbox", { name: "Cari kecamatan" })).toHaveValue("")
	})

	it("memperlakukan teks HTML sebagai teks biasa", async () => {
		const { user } = setup()
		await user.type(screen.getByRole("textbox", { name: "Cari kecamatan" }), "<b>x</b>")
		expect(screen.getByRole("status").querySelector("b")).toBeNull()
	})

	it("tetap responsif untuk teks pencarian 300 karakter", async () => {
		const { user } = setup()
		await user.click(screen.getByRole("textbox", { name: "Cari kecamatan" }))
		await user.paste("a".repeat(300))
		expect(screen.getByRole("status")).toBeVisible()
	})
})

describe("RankingList tanpa data", () => {
	it("memberi tahu bahwa data belum ada, tanpa tombol hapus pencarian", () => {
		setup(0)
		expect(screen.getByRole("status")).toHaveTextContent("Data kecamatan belum tersedia")
		expect(screen.queryByRole("button", { name: "Hapus pencarian" })).toBeNull()
	})

	it("memakai data dari cache bersama untuk profil warung makan", () => {
		const { queryClient } = setup()
		expect(
			queryClient.getQueryData(areaListQueryOptions(AREA_PROFILE.eatery).queryKey),
		).toHaveLength(30)
	})
})
