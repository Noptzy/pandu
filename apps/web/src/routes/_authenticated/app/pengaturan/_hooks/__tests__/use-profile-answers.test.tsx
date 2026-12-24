import { waitFor } from "@testing-library/react"
import type { BusinessProfile } from "@web/libs/api"
import { AREA_COPY } from "@web/routes/_authenticated/app/pengaturan/_constants/settings-copy.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { useProfileAnswers } from "../use-profile-answers.ts"

setupApiServer()
beforeEach(() => mockThirtyAreas())

const mount = (business: BusinessProfile) =>
	mountHook(() => useProfileAnswers(business), createTestQueryClient())

type Hook = Awaited<ReturnType<typeof mount>>

const values = (hook: Hook) => hook.value().rows.map((row) => row.value)

describe("useProfileAnswers", { timeout: 20_000 }, () => {
	it("menulis nama kecamatan, bukan nomornya", async () => {
		const hook = await mount(SAVED_BUSINESS)
		await waitFor(() => expect(values(hook)).toContain("Kiaracondong"))
		expect(hook.value().retakeSearch).toEqual({ ulang: "ya" })
	})

	it("menyebut belum ada bila kecamatan tidak dipilih", async () => {
		const hook = await mount({ ...SAVED_BUSINESS, areaId: null as unknown as number })
		expect(values(hook)).toContain(AREA_COPY.none)
	})

	it("mengaku gagal saat daftar kecamatan tidak bisa dimuat", async () => {
		apiServer.use(http.get("/api/areas", () => HttpResponse.json({}, { status: 403 })))
		const hook = await mount(SAVED_BUSINESS)
		await waitFor(() => expect(values(hook)).toContain(AREA_COPY.failed))
	})
})
