import { act, renderHook } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { assistantActions, assistantStore } from "../assistant-store.ts"
import type { Turn } from "../assistant-turns.ts"
import type { ChatSettings } from "../chat-context.ts"
import { useTurn } from "../use-turn.ts"
import { answered, mapOf, PENDING, rowOf } from "./turn-samples.ts"

afterEach(() => assistantActions.clear())

const settings = (changes: Partial<ChatSettings> = {}): ChatSettings => ({
	variant: "page",
	isGuest: false,
	known: [],
	onOpenMap: vi.fn(),
	...changes,
})

const mount = (turn: Turn, changes: Partial<ChatSettings> = {}) =>
	renderHook(() => useTurn(turn, settings(changes))).result.current

const COMPARED = answered({ map: mapOf(null, [1, 2]) })

describe("useTurn", () => {
	it("menahan peta, tabel, dan izin sampai seluruh teks muncul", () => {
		const turn = { ...COMPARED, shownWords: 1, approvals: [PENDING] }
		expect(mount(turn)).toMatchObject({
			map: null,
			hasTable: false,
			approvals: [],
			hasTools: false,
		})
		expect(mount({ ...turn, shownWords: null })).toMatchObject({ hasTable: true, hasTools: true })
	})

	it("menanam peta hanya di halaman Chat, di panel Peta cukup tautan", () => {
		expect(mount(COMPARED).map).not.toBeNull()
		expect(mount(COMPARED, { variant: "narrow" })).toMatchObject({ map: null, showsMapLink: true })
	})

	it("memakai keputusan izin terbaru dari server", () => {
		const approved = { ...PENDING, status: "approved" as const }
		const turn = answered({ approvals: [PENDING] })
		expect(mount(turn, { known: [approved] }).approvals).toEqual([approved])
	})

	it("menyembunyikan menu yang tidak perlu dibuat", () => {
		const turn = answered({ production: [rowOf({}), rowOf({ name: "Dimsum", quantity: 0 })] })
		expect(mount(turn).production.map((row) => row.name)).toEqual(["Seblak"])
	})

	it("menawarkan simpan hanya kepada tamu yang membandingkan", () => {
		expect(mount(COMPARED, { isGuest: true }).offersSave).toBe(true)
		expect(mount(COMPARED).offersSave).toBe(false)
	})

	it("membuka peta pada kecamatan yang dipilih pengguna", () => {
		const onOpenMap = vi.fn()
		mount({ ...COMPARED, pickedArea: 2 }, { onOpenMap }).openMap()
		expect(onOpenMap).toHaveBeenLastCalledWith({ mode: "kopi", select: 2, compare: [] })
		mount(COMPARED, { onOpenMap }).openMap()
		expect(onOpenMap).toHaveBeenLastCalledWith({ mode: "kopi", select: null, compare: [1, 2] })
	})

	it("mencatat pilihan peta dan buka tutup langkah kerja", () => {
		const id = assistantActions.begin("Bandingkan")
		const view = mount({ ...COMPARED, id })
		act(() => {
			view.pick(2)
			view.toggleWork()
		})
		expect(assistantStore.get().turns[0]).toMatchObject({ pickedArea: 2, stepsOpen: true })
	})
})
