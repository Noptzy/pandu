import { waitFor } from "@testing-library/react"
import {
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { HttpResponse, http } from "msw"
import { act } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { useDistrictField } from "../use-district-field.ts"

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(FRESH_SESSION)
	mockThirtyAreas()
})

describe("useDistrictField", { timeout: 20_000 }, () => {
	it("is disabled with a loading placeholder until the list arrives", async () => {
		const hook = await mountHook(useDistrictField)
		expect(hook.value()).toMatchObject({
			isDisabled: true,
			placeholder: "Memuat daftar kecamatan…",
			value: null,
		})
		await waitFor(() => expect(hook.value().items).toHaveLength(30))
		expect(hook.value()).toMatchObject({
			isDisabled: false,
			placeholder: "Pilih kecamatan",
			isFailed: false,
		})
	})

	it("stores the chosen id and echoes it back as text", async () => {
		const hook = await mountHook(useDistrictField)
		await waitFor(() => expect(hook.value().items).toHaveLength(30))
		act(() => hook.value().onChange("15"))
		expect(welcomeStore.get().areaId).toBe(15)
		expect(hook.value().value).toBe("15")
	})

	it("shows the stored error", async () => {
		const hook = await mountHook(useDistrictField)
		act(() => welcomeStore.setState((state) => ({ ...state, errors: { areaId: "Pilih" } })))
		expect(hook.value().error).toBe("Pilih")
	})

	it("fails closed and can retry", async () => {
		let healthy = false
		apiServer.use(
			http.get("/api/areas", () =>
				healthy ? HttpResponse.json({ data: [] }) : HttpResponse.error(),
			),
		)
		const hook = await mountHook(useDistrictField, createTestQueryClient())
		await waitFor(() => expect(hook.value().isFailed).toBe(true))
		expect(hook.value().isDisabled).toBe(true)
		healthy = true
		act(() => hook.value().retry())
		await waitFor(() => expect(hook.value().isFailed).toBe(false))
	})
})
