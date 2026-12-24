import { describe, expect, it } from "vitest"
import { areaTooltip, escapeHtml, pointTooltip } from "../map-tooltip.ts"

describe("escapeHtml", () => {
	it("mengganti semua karakter berbahaya", () => {
		expect(escapeHtml(`<a href="x" onclick='y'>&</a>`)).toBe(
			"&lt;a href=&quot;x&quot; onclick=&#39;y&#39;&gt;&amp;&lt;/a&gt;",
		)
	})

	it("membiarkan teks biasa dan string kosong", () => {
		expect(escapeHtml("Sukasari")).toBe("Sukasari")
		expect(escapeHtml("")).toBe("")
	})
})

describe("areaTooltip", () => {
	it("menampilkan skor dan peringkat untuk mode skor", () => {
		expect(areaTooltip("Coblong", "kopi", { level: 4, value: 78, rank: 2 })).toBe(
			'<div class="pk-tip"><b>Coblong</b><span>Skor 78 · peringkat 2</span></div>',
		)
		expect(areaTooltip("Coblong", "makan", { level: 1, value: 40, rank: 12 })).toContain(
			"Skor 40 · peringkat 12",
		)
	})

	it("menampilkan titik per kilometer persegi untuk mode sebaran", () => {
		expect(areaTooltip("Coblong", "sebaran", { level: 3, value: 1234.4, rank: 5 })).toContain(
			"1.234 titik per km²",
		)
	})

	it("hanya menampilkan nama bila nilai area tidak ada", () => {
		expect(areaTooltip("Coblong", "kopi", undefined)).toBe(
			'<div class="pk-tip"><b>Coblong</b></div>',
		)
	})

	it("meloloskan nama yang berisi tag", () => {
		const html = areaTooltip("<img src=x onerror=alert(1)>", "kopi", undefined)
		expect(html).not.toContain("<img")
		expect(html).toContain("&lt;img src=x onerror=alert(1)&gt;")
	})
})

describe("pointTooltip", () => {
	it("menampilkan nama dan jenis usaha", () => {
		expect(pointTooltip("Kopi Satu", "cafe")).toBe(
			'<div class="pk-tip"><b>Kopi Satu</b><span>Kafe</span></div>',
		)
		expect(pointTooltip("Warung Dua", "restaurant")).toContain("<span>Restoran</span>")
		expect(pointTooltip("Cimol", "snack")).toContain("<span>Kedai camilan</span>")
	})

	it("memakai Tanpa nama bila nama kosong, null, atau tidak ada", () => {
		expect(pointTooltip("", "cafe")).toContain("<b>Tanpa nama</b>")
		expect(pointTooltip(null, "cafe")).toContain("<b>Tanpa nama</b>")
		expect(pointTooltip(undefined, "cafe")).toContain("<b>Tanpa nama</b>")
	})

	it("menghilangkan baris jenis bila jenisnya tidak dikenal atau tidak ada", () => {
		expect(pointTooltip("X", "bar")).not.toContain("<span>")
		expect(pointTooltip("X", undefined)).not.toContain("<span>")
	})

	it("meloloskan nama yang berisi tag", () => {
		expect(pointTooltip(`"><script>`, "cafe")).toContain("&quot;&gt;&lt;script&gt;")
	})
})
