import { act } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import {
	openResetLink,
	resetPasswordReset,
	resetStore,
} from "@web/routes/_public/atur-ulang-kata-sandi/_stores/reset-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { mockFieldErrors, mockRateLimit, recordBodies } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { useResetForm } from "../use-reset-form.ts"

setupApiServer()
afterEach(() => {
	resetPasswordReset()
	clearToasts()
})

const PATH = "/api/auth/reset-password"
const PASSWORD = "kata-sandi-baru-panjang"

function done() {
	return new HttpResponse(null, { status: 204 })
}

async function mount(password = PASSWORD) {
	const hook = await mountHook(useResetForm)
	act(() => hook.value().form.setFieldValue("password", password))
	return { hook, submit: () => act(() => hook.value().form.handleSubmit()) }
}

describe("useResetForm", () => {
	it("mengirim token tersimpan lalu menyatakan selesai", async () => {
		const seen = recordBodies("post", PATH, done)
		openResetLink("token-rahasia")
		await (await mount()).submit()
		expect(seen.bodies).toEqual([{ token: "token-rahasia", password: PASSWORD }])
		expect(resetStore.get()).toEqual({ token: null, status: "done" })
	})

	it("tidak mengirim tanpa token atau dengan kata sandi pendek", async () => {
		const seen = recordBodies("post", PATH, done)
		await (await mount()).submit()
		openResetLink("abc")
		await (await mount("pendek")).submit()
		expect(seen.bodies).toEqual([])
	})

	it("menandai tautan ditolak saat token tidak berlaku", async () => {
		mockFieldErrors("post", PATH, 422, "VALIDATION_FAILED", [
			{ location: "body.token", code: "RESET_TOKEN_INVALID" },
		])
		openResetLink("basi")
		await (await mount()).submit()
		expect(resetStore.get()).toEqual({ token: null, status: "rejected" })
	})

	it("menahan tombol setelah 429 dan menyimpan tokennya", async () => {
		mockRateLimit(PATH, 30)
		openResetLink("abc")
		const view = await mount()
		await view.submit()
		expect(resetStore.get()).toEqual({ token: "abc", status: "form" })
		expect(view.hook.value().isWaiting).toBe(true)
		expect(view.hook.value().submitLabel).toMatch(/^Coba lagi dalam/)
	})

	it("mengabaikan jawaban untuk tautan yang sudah diganti", async () => {
		apiServer.use(
			http.post(PATH, () => {
				openResetLink("baru")
				return done()
			}),
		)
		openResetLink("lama")
		await (await mount()).submit()
		expect(resetStore.get()).toEqual({ token: "baru", status: "form" })
	})
})
