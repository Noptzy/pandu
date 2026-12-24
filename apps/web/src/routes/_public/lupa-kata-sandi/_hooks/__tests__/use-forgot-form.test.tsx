import { act } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { forgotCooldown } from "@web/routes/_public/lupa-kata-sandi/_stores/forgot-cooldown.ts"
import {
	forgotStore,
	resetForgot,
} from "@web/routes/_public/lupa-kata-sandi/_stores/forgot-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockRateLimit, mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { HttpResponse } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { useForgotForm } from "../use-forgot-form.ts"

setupApiServer()
afterEach(() => {
	resetForgot()
	clearToasts()
})

const PATH = "/api/auth/forgot-password"

async function submit(email: string) {
	const hook = await mountHook(useForgotForm)
	act(() => hook.value().form.setFieldValue("email", email))
	await act(() => hook.value().form.handleSubmit())
	return hook
}

function accepted() {
	return recordBodies("post", PATH, () =>
		HttpResponse.json({ data: { accepted: true } }, { status: 202 }),
	)
}

describe("useForgotForm", () => {
	it("mengirim email yang sudah dirapikan lalu menandai terkirim", async () => {
		const seen = accepted()
		await submit("  rani@kopisenja.id  ")
		expect(seen.bodies).toEqual([{ email: "rani@kopisenja.id" }])
		expect(forgotStore.get()).toEqual({ email: "rani@kopisenja.id", sent: true })
	})

	it("tidak mengirim apa pun saat emailnya salah", async () => {
		const seen = accepted()
		await submit("bukan-email")
		expect(seen.bodies).toEqual([])
		expect(forgotStore.get().sent).toBe(false)
	})

	it("mengunci tombol dengan hitung mundur setelah 429", async () => {
		mockRateLimit(PATH, 30)
		const hook = await submit("rani@kopisenja.id")
		expect(forgotStore.get().sent).toBe(false)
		expect(hook.value().isWaiting).toBe(true)
		expect(hook.value().submitLabel).toMatch(/^Coba lagi dalam \d+ detik$/)
	})

	it("tidak mengirim lagi selama masih menunggu", async () => {
		const seen = accepted()
		forgotCooldown.start(30)
		await submit("rani@kopisenja.id")
		expect(seen.bodies).toEqual([])
	})

	it("tetap di isian saat server gagal", async () => {
		mockServerError("post", PATH)
		const hook = await submit("rani@kopisenja.id")
		expect(forgotStore.get().sent).toBe(false)
		expect(hook.value().submitLabel).toBe("Kirim tautan")
	})
})
