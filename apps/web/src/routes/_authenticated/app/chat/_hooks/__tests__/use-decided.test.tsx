import { waitFor } from "@testing-library/react"
import { decided } from "@web/routes/_authenticated/app/chat/__tests__/chat-fixtures.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { useDecided } from "../use-decided.ts"

setupApiServer()

describe("useDecided", { timeout: 20_000 }, () => {
	it("meminta izin yang sudah diputuskan saja", async () => {
		const asked: (string | null)[] = []
		apiServer.use(
			http.get("/api/approvals", ({ request }) => {
				asked.push(new URL(request.url).searchParams.get("status"))
				return HttpResponse.json({ data: [decided()] })
			}),
		)
		const hook = await mountHook(useDecided, createTestQueryClient())
		await waitFor(() => expect(hook.value().rows).toHaveLength(1))
		expect(hook.value().decided[0]?.id).toBe("a1")
		expect(asked).toEqual(["decided"])
	})

	it("kosong saat server gagal", async () => {
		apiServer.use(http.get("/api/approvals", () => HttpResponse.error()))
		const hook = await mountHook(useDecided, createTestQueryClient())
		expect(hook.value()).toEqual({ decided: [], rows: [] })
	})
})
