import { describe, expect, it } from "vitest"
import { safeRedirect } from "../safe-redirect.ts"

describe("safeRedirect", () => {
	it.each([
		["/app/chat", "/app/chat"],
		["/app/peta?kecamatan=15", "/app/peta?kecamatan=15"],
		["/app/produksi#menu", "/app/produksi#menu"],
		["/app/peta?tanya=kopi%20susu", "/app/peta?tanya=kopi%20susu"],
		["/", "/"],
		["/peta/../app/chat", "/app/chat"],
		["/app/menu%20baru", "/app/menu%20baru"],
	])("keeps the internal path %j", (value, expected) => {
		expect(safeRedirect(value)).toBe(expected)
	})

	it.each([
		"//evil.com",
		"//evil.com/app",
		"///evil.com",
		"/\\evil.com",
		"\\\\evil.com",
		"/\t/evil.com",
		"/\n/evil.com",
		"/\r/evil.com",
		"/ /evil.com",
		"https://evil.com",
		"http://evil.com/app/chat",
		"javascript:alert(1)",
		"JaVaScRiPt:alert(1)",
		"data:text/html,<script>alert(1)</script>",
		"vbscript:msgbox(1)",
		"mailto:a@b.id",
		"evil.com",
		"app/beranda",
		"",
		"   ",
		"/%00",
		"/%2F/evil.com",
		"/%2f%2fevil.com",
		"/%5Cevil.com",
		"/%E0%A4%A",
		"/\u0000",
		"/\u007f",
	])("rejects the hostile or malformed value %j", (value) => {
		expect(safeRedirect(value)).toBeNull()
	})

	it.each([
		"/masuk",
		"/masuk/",
		"/masuk?redirect=/app/chat",
		"/daftar",
		"/lupa-kata-sandi",
		"/atur-ulang-kata-sandi",
		"/masuk/apa-saja",
		"/MASUK",
		"/Masuk/",
		"/DAFTAR?x=1",
		"/Lupa-Kata-Sandi",
		"/ATUR-ULANG-KATA-SANDI",
		"/%4Dasuk",
		"/m%61suk",
	])("refuses to loop back to the public page %j", (value) => {
		expect(safeRedirect(value)).toBeNull()
	})

	it("does not mistake a longer path for a blocked page", () => {
		expect(safeRedirect("/masuk-lagi")).toBe("/masuk-lagi")
		expect(safeRedirect("/daftarkan")).toBe("/daftarkan")
	})

	it.each([undefined, null, 0, 1, true, {}, [], ["/app"], () => "/app", Symbol("x")])(
		"rejects the non-string %s",
		(value) => {
			expect(safeRedirect(value)).toBeNull()
		},
	)

	it("handles a 100000-character value without hanging", () => {
		const long = `/${"a".repeat(100_000)}`
		expect(safeRedirect(long)).toBe(long)
		expect(safeRedirect(`//${"a".repeat(100_000)}`)).toBeNull()
	})

	it("never returns a value with an origin", () => {
		for (const value of ["/a", "/a?b=https://evil.com", "/a#//evil.com"]) {
			expect(safeRedirect(value)?.startsWith("/")).toBe(true)
			expect(safeRedirect(value)?.startsWith("//")).toBe(false)
		}
	})
})
