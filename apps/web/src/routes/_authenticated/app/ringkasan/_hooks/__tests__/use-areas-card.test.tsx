import { act, waitFor } from "@testing-library/react"
import {
	mockHome,
	watched,
} from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { describe, expect, it } from "vitest"
import { useAreasCard } from "../use-areas-card.ts"

setupApiServer()

const mount = () => mountHook(useAreasCard, createTestQueryClient())

describe("useAreasCard", { timeout: 20_000 }, () => {
	it("menaruh lokasi sendiri di atas incaran", async () => {
		mockHome({ watchlist: [watched(2), watched(3)] })
		const hook = await mount()
		await waitFor(() => expect(hook.value().rows).toHaveLength(3))
		expect(hook.value().rows.map((row) => row.isOwn)).toEqual([true, false, false])
		expect(hook.value().title).toBe("Lokasimu dan 2 area incaran")
	})

	it("kosong untuk usaha baru tanpa incaran", async () => {
		mockHome({ business: { ...SAVED_BUSINESS, stage: "baru", areaId: null as unknown as number } })
		const hook = await mount()
		await waitFor(() => expect(hook.value().isEmpty).toBe(true))
	})

	it("menandai gagal lalu pulih setelah dicoba lagi", async () => {
		mockHome()
		mockServerError("get", "/api/watchlist")
		const hook = await mount()
		await waitFor(() => expect(hook.value().hasFailed).toBe(true), { timeout: 15_000 })
		expect(hook.value()).toMatchObject({ rows: [], isLoading: false, isEmpty: false })
		mockHome()
		act(() => hook.value().retry())
		await waitFor(() => expect(hook.value().rows).toHaveLength(1))
	})
})
