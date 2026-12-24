import { act, renderHook } from "@testing-library/react"
import { controllerActions } from "@web/routes/peta/_stores/map-controller-store.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { makeController } from "@web/test-utils/fake-controller.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useRankingList } from "../use-ranking-list.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)
vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

beforeEach(() => {
	mapActions.reset()
	controllerActions.clear()
	resetRouteApi()
})

function setup(count?: number) {
	const { wrapper } = createPetaWrapper(count)
	return renderHook(() => useRankingList(), { wrapper })
}

describe("urutan per mode", () => {
	it("kedai kopi: 30 kecamatan dari peringkat 1", () => {
		const { result } = setup()
		expect(result.current.title).toBe("Peringkat untuk kedai kopi")
		expect(result.current.subtitle).toBe("Skor 0 sampai 100")
		expect(result.current.rows).toHaveLength(30)
		expect(result.current.rows.map((row) => row.rank)).toEqual(
			Array.from({ length: 30 }, (_, i) => i + 1),
		)
		expect(result.current.rows[0]?.name).toBe("Kiaracondong")
	})

	it("warung makan: memakai daftar profil warung makan", () => {
		resetRouteApi({ mode: "makan" })
		const { result } = setup()
		expect(result.current.title).toBe("Peringkat untuk warung makan")
		expect(result.current.rows[0]?.id).toBe(29)
	})

	it("kepadatan: urut peringkat kepadatan dengan satuan per km²", () => {
		resetRouteApi({ mode: "sebaran" })
		const { result } = setup()
		expect(result.current.title).toBe("Kecamatan terpadat usaha F&B")
		expect(result.current.subtitle).toBe("Titik per km²")
		expect(result.current.rows[0]?.caption).toBe("86 usaha, 4,2 km²")
		expect(result.current.rows.map((row) => row.rank)).toEqual(
			Array.from({ length: 30 }, (_, i) => i + 1),
		)
	})
})

describe("pencarian", () => {
	it("menyaring nama tanpa beda huruf besar kecil dan spasi tepi", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("  COBL "))
		expect(result.current.rows.map((row) => row.name)).toEqual(["Coblong"])
		expect(result.current.empty).toBeNull()
	})

	it("mengosongkan daftar dengan keadaan kosong ramah bila tidak ada yang cocok", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("zzz"))
		expect(result.current.rows).toEqual([])
		expect(result.current.empty).toEqual({
			title: "Tidak ada kecamatan yang cocok: “zzz”",
			hint: "Periksa ejaannya atau tulis sebagian nama saja, misalnya Cibe.",
			canClear: true,
		})
	})

	it("memotong teks pencarian yang sangat panjang pada pesan kosong", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("x".repeat(300)))
		expect(result.current.empty?.title.length).toBeLessThan(90)
	})

	it("menghapus pencarian dan mengembalikan 30 baris", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("zzz"))
		act(() => result.current.clearSearch())
		expect(result.current.searchText).toBe("")
		expect(result.current.rows).toHaveLength(30)
	})

	it("menganggap % dan _ sebagai huruf biasa", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("%"))
		expect(result.current.rows).toEqual([])
	})

	it("menyatakan data belum ada, bukan pencarian gagal, bila API mengembalikan daftar kosong", () => {
		const { result } = setup(0)
		expect(result.current.empty).toMatchObject({
			title: "Data kecamatan belum tersedia",
			canClear: false,
		})
	})

	it("menampilkan satu kecamatan bila hanya ada satu", () => {
		expect(setup(1).result.current.rows).toHaveLength(1)
	})
})

describe("sorotan dan pilihan", () => {
	it("menandai baris terpilih dan baris yang disorot dari peta", () => {
		resetRouteApi({ area: 11 })
		const { result } = setup()
		act(() => mapActions.setHover(2))
		expect(result.current.rows.filter((row) => row.isSelected).map((row) => row.id)).toEqual([11])
		expect(result.current.selectedKey).toBe(11)
		expect(result.current.rows.filter((row) => row.isHot).map((row) => row.id)).toEqual([2])
	})

	it("mengatur hover dari baris dan melepasnya hanya untuk baris yang sama", () => {
		const { result } = setup()
		act(() => result.current.hover(3, true))
		act(() => result.current.hover(4, false))
		expect(result.current.rows.find((row) => row.id === 3)?.isHot).toBe(true)
		act(() => result.current.hover(3, false))
		expect(result.current.rows.some((row) => row.isHot)).toBe(false)
	})

	it("memilih baris dengan memusatkan peta pada kecamatan yang sudah terpilih", () => {
		const controller = makeController()
		const select = vi.spyOn(controller, "select")
		controllerActions.set(controller)
		resetRouteApi({ area: 5 })
		const { result } = setup()
		act(() => result.current.select(5))
		expect(select).toHaveBeenCalledWith(5, expect.objectContaining({ fly: true }))
	})

	it("memilih baris lain dengan mengubah alamat", () => {
		const { result } = setup()
		act(() => result.current.select(8))
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
	})
})

describe("nama aksesibel baris", () => {
	it("menambahkan kata dipilih hanya pada baris yang terpilih", () => {
		resetRouteApi({ area: 0 })
		const { result } = setup()
		const selected = result.current.rows.find((row) => row.id === 0)
		const other = result.current.rows.find((row) => row.id === 1)
		expect(selected?.label).toMatch(/, dipilih$/)
		expect(other?.label).not.toContain("dipilih")
	})

	it("tidak menambahkan kata dipilih pada baris mana pun bila belum ada pilihan", () => {
		const { result } = setup()
		expect(result.current.rows.some((row) => row.label.includes("dipilih"))).toBe(false)
		expect(result.current.selectedKey).toBeNull()
	})

	it("tetap menandai nomor 0 sebagai terpilih", () => {
		resetRouteApi({ area: 0 })
		expect(setup().result.current.selectedKey).toBe(0)
	})
})

describe("Enter pada kolom cari", () => {
	it("memilih hasil pertama", () => {
		const { result } = setup()
		act(() => result.current.setSearchText("bandung"))
		act(() => result.current.submitSearch({ key: "Enter" }))
		expect(routeApiState.navigate).toHaveBeenCalledTimes(1)
		expect(routeApiState.navigate.mock.calls[0]?.[0].search({})).toEqual({ area: 2 })
	})

	it("mengabaikan tombol lain dan hasil kosong", () => {
		const { result } = setup()
		act(() => result.current.submitSearch({ key: "a" }))
		act(() => result.current.setSearchText("zzz"))
		act(() => result.current.submitSearch({ key: "Enter" }))
		expect(routeApiState.navigate).not.toHaveBeenCalled()
	})
})
