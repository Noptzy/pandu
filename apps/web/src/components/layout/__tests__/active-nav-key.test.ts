import { describe, expect, it } from "vitest"
import { activeNavItem, activeNavKey } from "../active-nav-key.ts"

describe("activeNavKey", () => {
	it.each([
		["/app/ringkasan", "ringkasan"],
		["/app/peta", "peta"],
		["/app/produksi", "produksi"],
		["/app/chat", "chat"],
		["/app/pengaturan", "pengaturan"],
	])("%s activates %s", (pathname, key) => {
		expect(activeNavKey(pathname)).toBe(key)
	})

	it("keeps a page active on its sub pages", () => {
		expect(activeNavKey("/app/peta/kecamatan/12")).toBe("peta")
		expect(activeNavKey("/app/pengaturan/akun")).toBe("pengaturan")
	})

	it("ignores trailing slashes and letter case", () => {
		expect(activeNavKey("/app/peta/")).toBe("peta")
		expect(activeNavKey("/app/peta///")).toBe("peta")
		expect(activeNavKey("/App/Produksi")).toBe("produksi")
	})

	it("does not match a longer word that only starts the same", () => {
		expect(activeNavKey("/app/petaku")).toBeNull()
		expect(activeNavKey("/app/ringkasanku/peta")).toBeNull()
	})

	it("activates nothing outside the pages", () => {
		for (const pathname of ["", "/", "/app", "/app/", "/masuk", "/peta", "/sambutan", "app/peta"]) {
			expect(activeNavKey(pathname)).toBeNull()
		}
	})

	it("returns the whole item for the title", () => {
		expect(activeNavItem("/app/chat")?.label).toBe("Chat")
		expect(activeNavItem("/nowhere")).toBeNull()
	})
})
