import { act, configure, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { USER_MESSAGES } from "@web/libs/api/user-message.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { delay, HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { BUTTON_ACTIONS, FORM_ACTIONS, type Scenario } from "./worst-scenarios.ts"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()
beforeEach(() => clearToasts())

const SECRET = "SELECT password FROM users; panic at src/db.rs:42"
const EVERY = [...BUTTON_ACTIONS, ...FORM_ACTIONS]

const broken = () => problemResponse({ status: 500, code: "KODE_BARU_DARI_SERVER", detail: SECRET })

function answer(scenario: Scenario, respond: () => Response | Promise<Response>) {
	const calls = { count: 0 }
	apiServer.use(
		http[scenario.method](scenario.path, async () => {
			calls.count += 1
			return respond()
		}),
	)
	return calls
}

async function fail(scenario: Scenario, respond: () => Response) {
	const calls = answer(scenario, respond)
	const action = await scenario.mount()
	const shown = () => JSON.stringify([toastStore.get().items, action.formErrors?.()])
	await act(async () => action.send())
	await waitFor(() => expect(shown()).toContain(USER_MESSAGES.unavailable))
	expect(toastStore.get().items.filter((item) => item.kind === "success")).toEqual([])
	return { calls, action, shown }
}

describe("setiap mutasi dashboard saat server bermasalah", () => {
	it.each(EVERY)("$name: 500 berkode asing hanya memberi pesan umum", async (scenario) => {
		const { shown } = await fail(scenario, broken)
		expect(shown()).not.toContain("SELECT")
		expect(shown()).not.toContain("KODE_BARU")
	})

	it.each(EVERY)("$name: jaringan putus bukan keberhasilan dan bisa diulang", async (scenario) => {
		const { calls, action } = await fail(scenario, () => HttpResponse.error())
		expect(calls.count).toBe(1)
		await waitFor(() => expect(action.busy?.() ?? false).toBe(false))
		await act(async () => action.send())
		await waitFor(() => expect(calls.count).toBe(2))
	})
})

describe("respons lambat", () => {
	it.each(BUTTON_ACTIONS)("$name: tekan dua kali tetap satu permintaan", async (scenario) => {
		const calls = answer(scenario, async () => {
			await delay(300)
			return broken()
		})
		const action = await scenario.mount()
		act(() => action.send())
		await waitFor(() => expect(action.busy?.()).toBe(true))
		act(() => action.send())
		await waitFor(() => expect(action.busy?.()).toBe(false))
		expect(calls.count).toBe(1)
	})
})
