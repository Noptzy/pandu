import { focusManager, type QueryClient } from "@tanstack/react-query"
import { screen, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { ApiError } from "@web/libs/api"
import { authKeys } from "@web/libs/auth"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockServerError, mockSession } from "@web/test-utils/auth-server"
import { openApp } from "@web/test-utils/open-app"
import { renderAt } from "@web/test-utils/render-app"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

const LOAD_MS = 15000
const OTHER_USER_ID = "0c9f1d62-77aa-4c0e-9b3e-6a1d2f4e8b55"

afterEach(() => clearToasts())

function countMeCalls(session: typeof ONBOARDED_SESSION | null) {
	let calls = 0
	apiServer.use(
		http.get("/api/auth/me", () => {
			calls += 1
			return session
				? HttpResponse.json({ data: session })
				: HttpResponse.json(
						{ type: "about:blank", title: "x", status: 401, code: "UNAUTHORIZED", requestId: null },
						{ status: 401, headers: { "Content-Type": "application/problem+json" } },
					)
		}),
	)
	return () => calls
}

async function refocusWindow(queryClient: QueryClient) {
	await queryClient.invalidateQueries({ queryKey: authKeys.session, refetchType: "none" })
	focusManager.setFocused(false)
	focusManager.setFocused(true)
}

describe("sesi habis di tab yang terbuka", { timeout: 45000 }, () => {
	it("mengalihkan ke /masuk saat fokus jendela kembali dan sesi sudah habis di server", async () => {
		const { router, queryClient } = await openApp("/app/chat")
		const calls = countMeCalls(null)
		await refocusWindow(queryClient)
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), {
			timeout: LOAD_MS,
		})
		expect(router.state.location.search).toEqual({ redirect: "/app/chat" })
		expect(
			await screen.findByRole(
				"heading",
				{ level: 1, name: "Masuk ke PANDU" },
				{ timeout: LOAD_MS },
			),
		).toBeInTheDocument()
		expect(toastStore.get().items.map((item) => item.title)).toEqual(["Sesi kamu sudah habis"])
		expect(queryClient.getQueryData(["menu", "private"])).toBeUndefined()
		expect(queryClient.getQueryData(authKeys.session)).toBeNull()
		await new Promise((resolve) => setTimeout(resolve, 300))
		expect(calls()).toBe(1)
		expect(toastStore.get().items).toHaveLength(1)
	})

	it("mengingat halaman beserta parameternya untuk kembali setelah masuk lagi", async () => {
		const { router, queryClient } = await openApp("/app/produksi")
		countMeCalls(null)
		await refocusWindow(queryClient)
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), {
			timeout: LOAD_MS,
		})
		expect(router.state.location.search).toEqual({ redirect: "/app/produksi" })
	})

	it("tidak mengalihkan dan tidak menampilkan 'sesi habis' saat server hanya gagal sementara", async () => {
		const { router, queryClient } = await openApp("/app/chat")
		mockServerError("get", "/api/auth/me")
		await refocusWindow(queryClient)
		await new Promise((resolve) => setTimeout(resolve, 500))
		expect(router.state.location.pathname).toBe("/app/chat")
		expect(toastStore.get().items).toHaveLength(0)
		expect(queryClient.getQueryData(["menu", "private"])).toEqual([1, 2, 3])
	})

	it("tidak mengalihkan saat jaringan putus sebentar", async () => {
		const { router, queryClient } = await openApp("/app/chat")
		mockNetworkFailure("get", "/api/auth/me")
		await refocusWindow(queryClient)
		await new Promise((resolve) => setTimeout(resolve, 500))
		expect(router.state.location.pathname).toBe("/app/chat")
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("mengosongkan cache dan memuat ulang saat pengguna lain sudah masuk di tab lain", async () => {
		const { router, queryClient } = await openApp("/app/chat")
		const reload = vi.spyOn(router, "navigate").mockResolvedValue(undefined)
		mockSession({
			...ONBOARDED_SESSION,
			user: { ...ONBOARDED_SESSION.user, id: OTHER_USER_ID, name: "Budi" },
		})
		await refocusWindow(queryClient)
		await waitFor(() => expect(reload).toHaveBeenCalled(), { timeout: LOAD_MS })
		expect(reload).toHaveBeenCalledWith({ href: "/app/chat", reloadDocument: true })
		expect(queryClient.getQueryData(["menu", "private"])).toBeUndefined()
		expect(queryClient.getQueryData<typeof ONBOARDED_SESSION>(authKeys.session)?.user.id).toBe(
			OTHER_USER_ID,
		)
		expect(toastStore.get().items).toHaveLength(0)
	})

	it("mengosongkan cache saat sesi habis dan 401 datang dari permintaan biasa", async () => {
		const { router, queryClient } = await openApp("/app/chat")
		await queryClient
			.fetchQuery({
				queryKey: ["menu", "list"],
				queryFn: () =>
					Promise.reject(
						new ApiError({ status: 401, code: "UNAUTHORIZED", requestId: null, errors: [] }),
					),
				retry: false,
			})
			.catch(() => undefined)
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), {
			timeout: LOAD_MS,
		})
		expect(queryClient.getQueryData(["menu", "private"])).toBeUndefined()
	})
})

describe("pengunjung di halaman publik", { timeout: 30000 }, () => {
	function unauthorized() {
		return new ApiError({ status: 401, code: "UNAUTHORIZED", requestId: null, errors: [] })
	}

	it.each(["/", "/masuk", "/daftar"])(
		"tidak pernah melihat 'sesi habis' di %s saat sebuah permintaan dijawab 401",
		async (path) => {
			mockSession(null)
			const router = renderAt(path)
			await screen.findByRole("heading", { level: 1 }, { timeout: LOAD_MS }).catch(() => undefined)
			const queryClient = router.options.context.queryClient
			await queryClient
				.fetchQuery({
					queryKey: ["areas", "list", "x"],
					queryFn: () => Promise.reject(unauthorized()),
					retry: false,
				})
				.catch(() => undefined)
			await new Promise((resolve) => setTimeout(resolve, 200))
			expect(toastStore.get().items).toHaveLength(0)
			expect(router.state.location.pathname).toBe(path)
		},
	)

	it("tidak melihat 'sesi habis' saat pemeriksaan sesi di halaman masuk dijawab 401", async () => {
		mockSession(null)
		const router = renderAt("/masuk")
		await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" }, { timeout: LOAD_MS })
		expect(toastStore.get().items).toHaveLength(0)
		expect(router.state.location.pathname).toBe("/masuk")
	})
})
