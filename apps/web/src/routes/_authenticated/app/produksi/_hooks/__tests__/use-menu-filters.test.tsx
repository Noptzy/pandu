import { act, configure } from "@testing-library/react"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { resetSearch, searchNow } from "@web/test-utils/search-route-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useMenuFilters } from "../use-menu-filters.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

beforeEach(() => resetSearch({ tab: "menu", halaman: 3 }))

const settle = () => act(() => new Promise((resolve) => setTimeout(resolve, 320)))

describe("useMenuFilters", () => {
	it("menunda pencarian lalu kembali ke halaman pertama", async () => {
		const hook = await mountHook(useMenuFilters)
		act(() => hook.value().changeText("ko"))
		act(() => hook.value().changeText(" kopi "))
		expect(searchNow()).toEqual({ tab: "menu", halaman: 3 })
		await settle()
		expect(searchNow()).toEqual({ tab: "menu", q: "kopi" })
	})

	it("mengabaikan satu huruf", async () => {
		const hook = await mountHook(useMenuFilters)
		act(() => hook.value().changeText("k"))
		await settle()
		expect(searchNow().q).toBeUndefined()
		expect(hook.value().text).toBe("k")
	})

	it("menyimpan kategori dan urutan di alamat, tanpa nilai bawaan", async () => {
		const hook = await mountHook(useMenuFilters)
		act(() => hook.value().changeCategory("camilan"))
		act(() => hook.value().changeSort("nama"))
		expect(searchNow()).toEqual({ tab: "menu", kategori: "camilan", urut: "nama" })
		act(() => hook.value().changeCategory("semua"))
		act(() => hook.value().changeSort("laku"))
		expect(searchNow()).toEqual({ tab: "menu" })
	})

	it("membersihkan filter dan membatalkan pencarian yang tertunda", async () => {
		const hook = await mountHook(useMenuFilters)
		act(() => hook.value().changeText("kopi"))
		act(() => hook.value().clear())
		await settle()
		expect(hook.value().text).toBe("")
		expect(searchNow()).toEqual({ tab: "menu" })
	})
})
