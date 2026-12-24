import { MutationObserver } from "@tanstack/react-query"
import { createMemoryHistory } from "@tanstack/react-router"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { ApiError } from "@web/libs/api"
import { authKeys } from "@web/libs/auth"
import { PendingPage } from "@web/routes/_components"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { afterEach, describe, expect, it } from "vitest"
import { createAppRouter } from "../router"

describe("createAppRouter", () => {
	it("memberi router sebuah QueryClient lewat context", () => {
		const { router, queryClient } = createAppRouter()

		expect(router.options.context.queryClient).toBe(queryClient)
	})

	it("memuat data rute saat pengguna mengarahkan kursor", () => {
		const { router } = createAppRouter()

		expect(router.options.defaultPreload).toBe("intent")
	})

	it("menampilkan halaman memuat sampai halaman siap, bukan layar kosong", () => {
		const { router } = createAppRouter()

		expect(router.options.defaultPendingComponent).toBe(PendingPage)
	})

	it("membuat router dan QueryClient baru di setiap panggilan", () => {
		const first = createAppRouter()
		const second = createAppRouter()

		expect(first.router).not.toBe(second.router)
		expect(first.queryClient).not.toBe(second.queryClient)
	})

	it("memakai riwayat yang diberikan", () => {
		const history = createMemoryHistory({ initialEntries: ["/masuk"] })
		const { router } = createAppRouter(history)

		expect(router.history).toBe(history)
	})
})

function unauthorized() {
	return new ApiError({ status: 401, code: "UNAUTHORIZED", requestId: null, errors: [] })
}

async function openProduction(search = "") {
	const history = createMemoryHistory({ initialEntries: [`/app/produksi${search}`] })
	const app = createAppRouter(history)
	app.queryClient.setQueryData(authKeys.session, ONBOARDED_SESSION)
	await app.router.load()
	return app
}

describe("session expiry wired into the query client", () => {
	afterEach(() => clearToasts())

	it("sends the user to /masuk with the page to come back to when a query answers 401", async () => {
		const { router, queryClient } = await openProduction("?menu=1")
		expect(router.state.location.pathname).toBe("/app/produksi")
		await queryClient
			.fetchQuery({
				queryKey: ["menu", "list"],
				queryFn: () => Promise.reject(unauthorized()),
				retry: false,
			})
			.catch(() => undefined)
		await router.load()
		expect(router.state.location.pathname).toBe("/masuk")
		expect(router.state.location.search).toEqual({ redirect: "/app/produksi?menu=1" })
		expect(queryClient.getQueryData(authKeys.session)).toBeNull()
		expect(toastStore.get().items.map((item) => item.title)).toEqual(["Sesi kamu sudah habis"])
	})

	it("does the same when a mutation answers 401", async () => {
		const { router, queryClient } = await openProduction()
		await new MutationObserver(queryClient, {
			mutationKey: ["menu", "save"],
			mutationFn: () => Promise.reject(unauthorized()),
		})
			.mutate()
			.catch(() => undefined)
		await router.load()
		expect(router.state.location.pathname).toBe("/masuk")
	})

	it("leaves the user alone when the login mutation itself answers 401", async () => {
		const { router, queryClient } = await openProduction()
		await new MutationObserver(queryClient, {
			mutationKey: authKeys.login,
			mutationFn: () => Promise.reject(unauthorized()),
		})
			.mutate()
			.catch(() => undefined)
		await router.load()
		expect(router.state.location.pathname).toBe("/app/produksi")
		expect(queryClient.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})

	it("leaves the user alone for any other failure", async () => {
		const { router, queryClient } = await openProduction()
		await queryClient
			.fetchQuery({
				queryKey: ["menu", "list"],
				queryFn: () => Promise.reject(new Error("boom")),
				retry: false,
			})
			.catch(() => undefined)
		expect(router.state.location.pathname).toBe("/app/produksi")
		expect(toastStore.get().items).toHaveLength(0)
	})
})
