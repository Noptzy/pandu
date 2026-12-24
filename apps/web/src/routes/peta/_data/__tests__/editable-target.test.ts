import { afterEach, describe, expect, it } from "vitest"
import { isEditableTarget } from "../editable-target.ts"

afterEach(() => {
	document.body.replaceChildren()
})

function mount(html: string) {
	document.body.innerHTML = html
	return document.body.firstElementChild
}

describe("isEditableTarget", () => {
	it.each([
		["input", "<input />"],
		["textarea", "<textarea></textarea>"],
		["select", "<select></select>"],
		["contenteditable", '<div contenteditable="true"></div>'],
	])("mengenali %s", (_name, html) => {
		expect(isEditableTarget(mount(html))).toBe(true)
	})

	it("mengenali elemen di dalam kolom isian", () => {
		mount('<div contenteditable="true"><b>teks</b></div>')
		expect(isEditableTarget(document.querySelector("b"))).toBe(true)
	})

	it.each([
		["tombol", "<button></button>"],
		["teks", "<p></p>"],
	])("mengabaikan %s", (_name, html) => {
		expect(isEditableTarget(mount(html))).toBe(false)
	})

	it("mengabaikan target kosong atau bukan elemen", () => {
		expect(isEditableTarget(null)).toBe(false)
		expect(isEditableTarget(document)).toBe(false)
		expect(isEditableTarget(window)).toBe(false)
	})
})
