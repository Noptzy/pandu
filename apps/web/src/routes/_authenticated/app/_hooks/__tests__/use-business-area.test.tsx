import { waitFor } from "@testing-library/react"
import { mockHome } from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { describe, expect, it } from "vitest"
import { useBusinessArea } from "../use-business-area.ts"

setupApiServer()

const mount = () => mountHook(useBusinessArea, createTestQueryClient())

describe("useBusinessArea", { timeout: 20_000 }, () => {
	it("menemukan kecamatan usaha dengan profil yang sesuai", async () => {
		mockHome({ business: { ...SAVED_BUSINESS, fnbType: "makan" } })
		const hook = await mount()
		await waitFor(() => expect(hook.value().area?.id).toBe(15))
		expect(hook.value().profile).toBe("eatery")
	})

	it("tidak menebak kecamatan bila belum dipilih", async () => {
		mockHome({ business: { ...SAVED_BUSINESS, areaId: null as unknown as number } })
		const hook = await mount()
		await waitFor(() => expect(hook.value().areas.isSuccess).toBe(true))
		expect(hook.value().area).toBeNull()
	})
})
