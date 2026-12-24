import { waitFor } from "@testing-library/react"
import {
	APPROVAL,
	mockHome,
} from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { useSummaryPage } from "../use-summary-page.ts"

setupApiServer()

const mount = () => mountHook(useSummaryPage, createTestQueryClient())

describe("useSummaryPage", { timeout: 20_000 }, () => {
	it("memakai nama usaha dan izin pertama yang menunggu", async () => {
		mockHome({ pending: [APPROVAL, { ...APPROVAL, id: "a2" }] })
		const hook = await mount()
		await waitFor(() => expect(hook.value().approval?.id).toBe("a1"))
		await waitFor(() => expect(hook.value().name).toBe("Kopi Senja"))
		expect(hook.value().today).toMatch(/^\p{Lu}\p{L}+, \d{1,2} \p{Lu}\p{L}+ \d{4}$/u)
	})

	it("tetap punya judul saat data usaha gagal", async () => {
		mockHome()
		apiServer.use(http.get("/api/business", () => HttpResponse.error()))
		const hook = await mount()
		expect(hook.value()).toMatchObject({ name: "Usahamu", approval: null })
		expect(() => hook.value().focusAreas()).not.toThrow()
	})
})
