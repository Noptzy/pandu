import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { buildSummaries, pick } from "@web/test-utils/peta-fixtures.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { act } from "react"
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

function chosenArea(): number | undefined {
	return routeApiState.navigate.mock.calls.at(-1)?.[0].search({}).area
}

describe("RankingList berisi", () => {
	it("menampilkan 30 kecamatan berperingkat dengan nama, vonis, dan skor", () => {
		setup()
		expect(options()).toHaveLength(30)
		const first = within(pick(options(), 0))
		expect(first.getByText("Kiaracondong")).toBeVisible()
		expect(first.getByText("Potensial, 29 kafe")).toBeVisible()
		expect(first.getByText("89")).toBeVisible()
		expect(first.getByText("1")).toBeVisible()
		expect(
			screen.getByRole("heading", { level: 2, name: "Peringkat untuk kedai kopi" }),
		).toBeVisible()
		expect(screen.getByText("Skor 0 sampai 100")).toBeVisible()
	})

	it("memberi kolom cari label yang bisa dibaca dan petunjuk contoh", () => {
		setup()
		expect(screen.getByRole("textbox", { name: "Cari kecamatan" })).toHaveAttribute(
			"placeholder",
			"Cari kecamatan, misalnya Coblong",
		)
	})

	it("menampilkan satu kecamatan bila hanya ada satu", () => {
		setup(1)
		expect(options()).toHaveLength(1)
	})

	it("memotong nama sangat panjang dengan elipsis tanpa merusak baris", () => {
		const long = {
			...pick(buildSummaries(), 0),
			name: "Kecamatan Dengan Nama Yang Sangat Panjang ".repeat(6).trim(),
		}
		setup(1, { coffee: [long] })
		const name = within(pick(options(), 0)).getByTitle(long.name)
		expect(name).toHaveClass("truncate")
	})

	it("menandai baris terpilih dan menggulirkannya ke dalam pandangan", async () => {
		resetRouteApi({ area: 11 })
		setup()
		const chosen = screen.getByRole("option", { name: /Coblong.*, dipilih$/ })
		expect(chosen).toHaveAttribute("aria-selected", "true")
		expect(
			options().filter((option) => option.getAttribute("aria-selected") === "true"),
		).toHaveLength(1)
		await waitFor(() => expect(scrollIntoView).toHaveBeenCalled())
	})

	it("tidak menggulir saat pilihan dibatalkan", async () => {
		vi.useFakeTimers({ toFake: ["requestAnimationFrame", "cancelAnimationFrame"] })
		try {
			resetRouteApi({ area: 11 })
			const { rerender } = setup()
			scrollIntoView.mockClear()
			resetRouteApi({})
			rerender()
			await vi.advanceTimersByTimeAsync(200)
			expect(scrollIntoView).not.toHaveBeenCalled()
		} finally {
			vi.useRealTimers()
		}
	})

	it("menyorot baris yang sedang dilewati kursor di peta", () => {
		setup()
		act(() => mapActions.setHover(2))
		expect(screen.getByRole("option", { name: /Bandung Kulon/ })).toHaveAttribute(
			"data-highlighted",
			"true",
		)
	})

	it("mengatur hover peta saat kursor masuk dan keluar dari baris", async () => {
		const { user } = setup()
		await user.hover(screen.getByRole("option", { name: /Cibiru/ }))
		expect(mapStore.get().hoverAreaId).toBe(9)
		await user.unhover(screen.getByRole("option", { name: /Cibiru/ }))
		expect(mapStore.get().hoverAreaId).toBeNull()
	})

	it("mengganti urutan dan judul saat mode berganti", () => {
		resetRouteApi({ mode: "sebaran" })
		setup()
		expect(
			screen.getByRole("heading", { level: 2, name: "Kecamatan terpadat usaha F&B" }),
		).toBeVisible()
		expect(screen.getByText("Titik per km²")).toBeVisible()
		expect(within(pick(options(), 0)).getByText("86 usaha, 4,2 km²")).toBeVisible()
	})
})

describe("RankingList papan ketik dan klik", () => {
	it("memilih kecamatan dengan klik", async () => {
		const { user } = setup()
		await user.click(screen.getByRole("option", { name: /Coblong/ }))
		expect(chosenArea()).toBe(11)
	})

	it("Tab masuk ke daftar, panah memindah fokus, dan Enter memilih", async () => {
		const { user } = setup()
		await user.tab()
		await user.tab()
		expect(screen.getByRole("listbox").contains(document.activeElement)).toBe(true)
		await user.keyboard("{ArrowDown}")
		await user.keyboard("{Enter}")
		expect(chosenArea()).toBe(1)
	})

	it("panah atas kembali ke baris sebelumnya", async () => {
		const { user } = setup()
		await user.click(screen.getByRole("option", { name: /Bandung Kulon/ }))
		routeApiState.navigate.mockClear()
		await user.keyboard("{ArrowUp}{Enter}")
		expect(chosenArea()).toBe(1)
	})

	it("Enter pada kolom cari memilih hasil pertama", async () => {
		const { user } = setup()
		await user.type(screen.getByRole("textbox", { name: "Cari kecamatan" }), "Bandung{Enter}")
		expect(chosenArea()).toBe(2)
	})
})
