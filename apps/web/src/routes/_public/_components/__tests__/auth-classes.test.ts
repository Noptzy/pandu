import { describe, expect, it } from "vitest"
import { FORM_GRID_CLASS, SUBMIT_BUTTON_CLASS } from "../auth-classes.ts"

describe("auth-classes", () => {
	it("membuat tombol kirim selebar kolom dan setinggi target sentuh", () => {
		expect(SUBMIT_BUTTON_CLASS).toContain("w-full")
		expect(SUBMIT_BUTTON_CLASS).toContain("h-12")
	})

	it("membesarkan teks isian di layar sentuh supaya halaman tidak membesar sendiri", () => {
		expect(FORM_GRID_CLASS).toContain("gap-[18px]")
		expect(FORM_GRID_CLASS).toContain("text-[16px]")
	})
})
