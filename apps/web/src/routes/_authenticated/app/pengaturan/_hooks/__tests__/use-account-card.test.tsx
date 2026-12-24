import { waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { mountHook } from "@web/test-utils/mount-hook"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { describe, expect, it } from "vitest"
import { useAccountCard } from "../use-account-card.ts"

setupApiServer()

describe("useAccountCard", () => {
	it("menampilkan nama dan email akun", async () => {
		mockSession(ONBOARDED_SESSION)
		const hook = await mountHook(useAccountCard, createTestQueryClient())
		await waitFor(() =>
			expect(hook.value().rows).toEqual([
				{ label: "Nama", value: "Rani Lestari" },
				{ label: "Email", value: "rani@kopisenja.id" },
			]),
		)
	})

	it("tetap kosong tanpa sesi", async () => {
		mockSession(null)
		const hook = await mountHook(useAccountCard, createTestQueryClient())
		expect(hook.value().rows.map((row) => row.value)).toEqual(["", ""])
	})
})
