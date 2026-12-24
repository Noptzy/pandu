import { waitFor } from "@testing-library/react"
import { clearToasts } from "@web/components/ui/toast-store.ts"
import {
	EMPTY_ANSWERS,
	type WelcomeAnswers,
} from "@web/routes/_authenticated/sambutan/_constants/welcome-values.ts"
import {
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import {
	mockFieldErrors,
	mockNetworkFailure,
	mockRateLimit,
	mockServerError,
	mockSession,
	recordBodies,
} from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { delay, HttpResponse, http } from "msw"
import { act } from "react"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { useWelcomeSubmit } from "../use-welcome-submit.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
})
afterEach(clearToasts)

const RUNNING: WelcomeAnswers = {
	...EMPTY_ANSWERS,
	stage: "jalan",
	areaId: 15,
	fnbType: "kopi",
	customers: ["mahasiswa", "mahasiswa"],
}

async function ready() {
	const hook = await mountHook(useWelcomeSubmit)
	await waitFor(() => expect(hook.queryClient.getQueryData(["auth", "session"])).toBeTruthy())
	return hook
}

describe("useWelcomeSubmit", { timeout: 20_000 }, () => {
	it("sends the business name from the session with the answers, without repeated customers", async () => {
		const seen = recordBodies("put", "/api/business", () => {
			mockSession(ONBOARDED_SESSION)
			return HttpResponse.json({ data: SAVED_BUSINESS })
		})
		const hook = await ready()
		await act(() => hook.value().submit(RUNNING))
		expect(seen.bodies).toEqual([
			{
				name: "Kopi Senja",
				stage: "jalan",
				areaId: 15,
				fnbType: "kopi",
				customers: ["mahasiswa"],
				priceRange: "menengah",
			},
		])
		expect(hook.router.state.location.pathname).toBe("/app/chat")
		expect(welcomeStore.get().submitting).toBe(false)
	})

	it("does not even ask the server for an incomplete answer set", async () => {
		let calls = 0
		apiServer.use(
			http.put("/api/business", () => {
				calls += 1
				return HttpResponse.json({})
			}),
		)
		const hook = await ready()
		await act(() => hook.value().submit({ ...RUNNING, fnbType: null }))
		expect(calls).toBe(0)
		expect(welcomeStore.get()).toMatchObject({ step: 1, submitting: false })
		expect(welcomeStore.get().notice).toContain("belum lengkap")
	})

	it("sends one request for a double submit", async () => {
		let calls = 0
		apiServer.use(
			http.put("/api/business", async () => {
				calls += 1
				await delay(80)
				mockSession(ONBOARDED_SESSION)
				return HttpResponse.json({ data: SAVED_BUSINESS })
			}),
		)
		const hook = await ready()
		await act(async () => {
			const first = hook.value().submit(RUNNING)
			await hook.value().submit(RUNNING)
			await first
		})
		expect(calls).toBe(1)
	})

	it("returns to the step of a field the server refused", async () => {
		mockFieldErrors("put", "/api/business", 422, "VALIDATION_FAILED", [
			{ location: "body.fnbType", code: "FNB_TYPE_UNKNOWN" },
		])
		const hook = await ready()
		await act(() => hook.value().submit(RUNNING))
		expect(welcomeStore.get()).toMatchObject({ step: 1, submitting: false })
		expect(welcomeStore.get().errors.fnbType).toBe("Pilih jenis usahamu.")
	})

	it.each([
		["a 429", () => mockRateLimit("/api/business", 30, "put"), "Coba lagi dalam 30 detik"],
		[
			"a dropped network",
			() => mockNetworkFailure("put", "/api/business"),
			"Layanan sedang bermasalah",
		],
		["a 500", () => mockServerError("put", "/api/business"), "Layanan sedang bermasalah"],
	])("shows a friendly notice for %s and stays on the summary", async (_name, arrange, text) => {
		arrange()
		const hook = await ready()
		await act(() => hook.value().submit(RUNNING))
		expect(welcomeStore.get().notice).toContain(text)
		expect(welcomeStore.get().notice).not.toMatch(/Rincian dari server|INTERNAL/)
		expect(welcomeStore.get().submitting).toBe(false)
		expect(hook.router.state.location.pathname).toBe("/")
	})
})
