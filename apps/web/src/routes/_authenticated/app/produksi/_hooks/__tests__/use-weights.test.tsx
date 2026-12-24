import { act, waitFor } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { toastStore } from "@web/components/ui/toast-store.ts"
import {
	makePriority,
	mockPriority,
	mockWeights,
	SAVED_TERLARIS,
} from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { PRESET_WEIGHTS } from "@web/routes/_authenticated/app/produksi/_constants/criteria.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { HttpResponse } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { useWeights } from "../use-weights.ts"

setupApiServer()

async function mounted() {
	const hook = await mountHook(useWeights, createTestQueryClient())
	await waitFor(() => expect(hook.value().ranking).toHaveLength(3))
	return hook
}

function server() {
	mockPriority()
	mockWeights()
}

const values = (fields: { value: number }[]) => fields.map((field) => field.value)
const saveServer = () =>
	recordBodies("put", "/api/production/weights", () => HttpResponse.json({ data: SAVED_TERLARIS }))

describe("useWeights", { timeout: 20_000 }, () => {
	afterEach(clearToasts)

	it("memulai dari bobot tersimpan", async () => {
		server()
		const hook = await mounted()
		expect(hook.value()).toMatchObject({ choice: "terlaris", total: 100, isDirty: false, max: 60 })
		expect(values(hook.value().fields)).toEqual([35, 15, 20, 15, 5, 10])
	})

	it("menyeimbangkan total saat satu kriteria digeser dan bisa dikembalikan", async () => {
		server()
		const hook = await mounted()
		act(() => hook.value().change("jual", 60))
		expect(hook.value()).toMatchObject({ choice: "custom", total: 100, isDirty: true })
		act(() => hook.value().change("jual", 0))
		expect(hook.value().total).toBe(100)
		act(() => hook.value().change("jual", 35))
		expect(values(hook.value().fields)).toEqual([35, 15, 20, 15, 5, 10])
		act(() => hook.value().change("margin", 55))
		expect(hook.value().total).toBe(100)
	})

	it("memilih preset, mempertahankan angka saat kustom, lalu kembali ke terlaris", async () => {
		server()
		const hook = await mounted()
		act(() => hook.value().choose("untung"))
		expect(values(hook.value().fields)).toEqual(Object.values(PRESET_WEIGHTS.untung))
		act(() => hook.value().choose("custom"))
		expect(hook.value().choice).toBe("custom")
		expect(values(hook.value().fields)).toEqual(Object.values(PRESET_WEIGHTS.untung))
		act(() => hook.value().reset())
		expect(hook.value()).toMatchObject({ choice: "terlaris", isDirty: false })
	})

	it("mengirim nama preset untuk preset dan angka untuk kustom", async () => {
		server()
		const seen = saveServer()
		const hook = await mounted()
		act(() => hook.value().choose("modal"))
		act(() => hook.value().submit())
		await waitFor(() => expect(hook.value().isDirty).toBe(false))
		act(() => hook.value().change("jual", 40))
		act(() => hook.value().submit())
		await waitFor(() => expect(seen.bodies).toHaveLength(2))
		expect(seen.bodies[0]).toEqual({ preset: "modal" })
		expect(seen.bodies[1]).toMatchObject({ weights: { jual: 40 } })
		await waitFor(() => expect(toastStore.get().items.length).toBeGreaterThan(0))
		expect(toastStore.get().items[0]?.title).toBe("Bobot disimpan")
	})

	it("mempertahankan perubahan bila penyimpanan gagal", async () => {
		server()
		mockServerError("put", "/api/production/weights")
		const hook = await mounted()
		act(() => hook.value().choose("untung"))
		act(() => hook.value().submit())
		await waitFor(() => expect(toastStore.get().items[0]?.title).toBe("Bobot belum tersimpan"))
		expect(hook.value()).toMatchObject({ choice: "untung", isDirty: true })
	})

	it("memberi tahu bila urutan belum bisa dihitung", async () => {
		mockWeights()
		mockPriority(makePriority({ items: [] }))
		const hook = await mountHook(useWeights, createTestQueryClient())
		await waitFor(() => expect(hook.value().rankingNotice).toContain("Tambahkan menu"))
		const zero = { jual: 0, margin: 100, tumbuh: 0, putar: 0, biaya: 0, basi: 0 }
		mockPriority(makePriority({}, zero))
		await act(() => hook.queryClient.invalidateQueries())
		await waitFor(() => expect(hook.value().rankingNotice).toContain("Simpan bobot ini dulu"))
	})

	it("menyatakan gagal saat bobot tidak bisa dimuat", async () => {
		mockPriority()
		mockServerError("get", "/api/production/weights")
		const hook = await mountHook(useWeights, createTestQueryClient())
		await waitFor(() => expect(hook.value().failure).not.toBeNull(), { timeout: 10_000 })
		expect(hook.value()).toMatchObject({ isReady: false, total: 0 })
		act(() => hook.value().change("jual", 50))
		act(() => hook.value().submit())
		expect(hook.value().isDirty).toBe(false)
	})
})
