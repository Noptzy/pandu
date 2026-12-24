import { act } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { toastStore } from "@web/components/ui/toast-store"
import { setupApiServer } from "@web/test-utils/api-server"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { HttpResponse } from "msw"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { useProfileForm } from "../use-profile-form.ts"

setupApiServer()
beforeEach(mockThirtyAreas)
afterEach(clearToasts)

const PATH = "/api/business"

function saved(name: string) {
	return recordBodies("put", PATH, () => HttpResponse.json({ data: { ...SAVED_BUSINESS, name } }))
}

async function mount(business = SAVED_BUSINESS) {
	const hook = await mountHook(() => useProfileForm(business), createTestQueryClient())
	const submit = async (name: string) => {
		act(() => hook.value().form.setFieldValue("name", name))
		await act(() => hook.value().form.handleSubmit())
	}
	return { hook, submit }
}

describe("useProfileForm", () => {
	it("menyimpan nama baru, semua jawaban ikut terkirim, lalu memberi tahu", async () => {
		const seen = saved("Kopi Pagi")
		const { hook, submit } = await mount()
		expect(hook.value().isUnchanged).toBe(true)
		await submit("  Kopi Pagi ")
		expect(seen.bodies).toEqual([expect.objectContaining({ name: "Kopi Pagi", areaId: 15 })])
		expect(toastStore.get().items).toMatchObject([
			{ kind: "success", title: "Nama usaha disimpan" },
		])
	})

	it.each(["Kopi Senja", " Kopi Senja ", "K"])("tidak mengirim apa pun untuk %j", async (name) => {
		const seen = saved("x")
		const { submit } = await mount()
		await submit(name)
		expect(seen.bodies).toEqual([])
	})

	it("menolak menyimpan saat jawaban awalnya belum lengkap", async () => {
		const seen = saved("x")
		const { submit } = await mount({ ...SAVED_BUSINESS, stage: null as unknown as string })
		await submit("Kopi Pagi")
		expect(seen.bodies).toEqual([])
		expect(toastStore.get().items).toMatchObject([{ kind: "danger" }])
	})

	it("mempertahankan yang diketik saat server gagal", async () => {
		mockServerError("put", PATH)
		const { hook, submit } = await mount()
		await submit("Kopi Pagi")
		expect(hook.value().form.state.values.name).toBe("Kopi Pagi")
		expect(toastStore.get().items).toMatchObject([
			{ kind: "danger", title: "Nama usaha belum tersimpan" },
		])
	})
})
