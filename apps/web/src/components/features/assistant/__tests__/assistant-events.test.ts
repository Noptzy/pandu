import { describe, expect, it } from "vitest"
import { parseAssistantEvent } from "../assistant-events.ts"
import { APPROVAL_DATA } from "./assistant-sse.ts"

describe("parseAssistantEvent", () => {
	it("mengubah permintaan persetujuan menjadi kartu yang masih menunggu", () => {
		const event = parseAssistantEvent("approval", APPROVAL_DATA)
		expect(event).toMatchObject({
			type: "approval",
			approval: { id: "appr-1", status: "pending", title: APPROVAL_DATA.title },
		})
	})

	it("menerjemahkan mode peta kepadatan menjadi sebaran", () => {
		const event = parseAssistantEvent("step", {
			id: "s1",
			status: "done",
			detail: "",
			map: { mode: "kepadatan", select: 0, compare: null },
		})
		expect(event).toMatchObject({ map: { mode: "sebaran", select: 0, compare: [] } })
	})

	it("menerima langkah tanpa perubahan peta", () => {
		const event = parseAssistantEvent("step", { id: "s1", status: "running", detail: "" })
		expect(event).toMatchObject({ type: "step", map: null })
	})

	it("melewati nama peristiwa yang tidak dikenal, termasuk nama bawaan objek", () => {
		expect(parseAssistantEvent("ping", {})).toBeNull()
		expect(parseAssistantEvent("toString", {})).toBeNull()
		expect(parseAssistantEvent("__proto__", {})).toBeNull()
	})

	it.each([
		["conversation", { conversationId: "" }],
		["plan", { steps: [{ id: "s1" }] }],
		["step", { id: "s1", status: "maybe", detail: "" }],
		["step", { id: "s1", status: "done", detail: "", map: { select: -1 } }],
		["approval", { ...APPROVAL_DATA, kind: "hapus_semua" }],
		["answer", { text: "x", mode: "gaib" }],
		["signin", null],
	])("menolak isi %s yang tidak sesuai kontrak", (name, data) => {
		expect(() => parseAssistantEvent(name, data)).toThrow()
	})

	it("tidak membawa pesan galat mentah dari server", () => {
		const event = parseAssistantEvent("error", { message: "panic: db down" })
		expect(event).toEqual({ type: "error" })
	})
})
