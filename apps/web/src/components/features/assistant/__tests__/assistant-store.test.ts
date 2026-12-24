import { beforeEach, describe, expect, it } from "vitest"
import {
	assistantActions,
	assistantSelectors,
	assistantStore,
	conversationFor,
} from "../assistant-store.ts"
import { settleTurn } from "../assistant-turns.ts"

beforeEach(() => assistantActions.forgetOwner())

describe("assistantStore", () => {
	it("menambah giliran dengan nomor yang tidak pernah dipakai ulang", () => {
		const first = assistantActions.begin("satu")
		assistantActions.clear()
		expect(assistantActions.begin("dua")).toBeGreaterThan(first)
		expect(assistantSelectors.turns(assistantStore.get())).toHaveLength(1)
	})

	it("sibuk selama ada giliran yang berjalan", () => {
		const id = assistantActions.begin("satu")
		expect(assistantSelectors.busy(assistantStore.get())).toBe(true)
		assistantActions.update(id, (turn) => settleTurn(turn, { status: "aborted" } as never))
		expect(assistantSelectors.busy(assistantStore.get())).toBe(false)
	})

	it("hanya memberikan percakapan kepada pemiliknya", () => {
		assistantActions.remember("c-1", "budi")
		expect(conversationFor("budi")).toBe("c-1")
		expect(conversationFor("sari")).toBeNull()
		expect(conversationFor(null)).toBeNull()
		assistantActions.forgetConversation()
		expect(conversationFor("budi")).toBeNull()
	})

	it("tidak menyimpan percakapan pengunjung tanpa akun", () => {
		assistantActions.remember("c-2", null)
		expect(assistantStore.get().conversation).toBeNull()
	})

	it("mempertahankan pemilik saat percakapan dibersihkan, tidak saat dilupakan", () => {
		assistantActions.setOwner("budi")
		assistantActions.clear()
		expect(assistantActions.ownerOf()).toBe("budi")
		assistantActions.forgetOwner()
		expect(assistantActions.ownerOf()).toBeUndefined()
	})
})
