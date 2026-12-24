import { describe, expect, it } from "vitest"
import { renderPetaShell } from "../render-peta-shell.tsx"

describe("renderPetaShell", () => {
	it("memuat judul, kotak cari, dan status memuat tanpa skrip", () => {
		const markup = renderPetaShell()

		expect(markup).toContain("Peta F&amp;B Kota Bandung")
		expect(markup).toContain('placeholder="Cari kecamatan, misalnya Coblong"')
		expect(markup).toContain('aria-busy="true"')
		expect(markup).not.toContain("<script")
	})

	it("memberi hasil yang sama setiap kali dibangun", () => {
		expect(renderPetaShell()).toBe(renderPetaShell())
	})
})
