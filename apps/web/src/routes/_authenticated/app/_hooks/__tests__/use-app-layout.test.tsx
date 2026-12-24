import { QueryClient } from "@tanstack/react-query"
import { act, screen, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { authKeys, LOGOUT_FAILED_TOAST_TITLE } from "@web/libs/auth"
import { problemResponse } from "@web/test-utils/api-handlers"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import {
	mockNetworkFailure,
	mockServerError,
	mockSession,
	recordBodies,
} from "@web/test-utils/auth-server"
import { renderInRouter } from "@web/test-utils/render-app"
import { delay, HttpResponse, http } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { useAppLayout } from "../use-app-layout.ts"

setupApiServer()

afterEach(() => clearToasts())

type Layout = ReturnType<typeof useAppLayout>

const captured: { current: Layout | null } = { current: null }

function Capture() {
	captured.current = useAppLayout()
	return <p>terpasang</p>
}

async function mountLayoutHook() {
	captured.current = null
	const queryClient = new QueryClient()
	const router = renderInRouter(<Capture />, queryClient)
	await screen.findByText("terpasang")
	return { captured, router, queryClient }
}

function noContent() {
	return new HttpResponse(null, { status: 204 })
}

describe("useAppLayout", { timeout: 20_000 }, () => {
	it("passes the real business name once the session is loaded", async () => {
		mockSession(ONBOARDED_SESSION)
		await mountLayoutHook()
		await waitFor(() => expect(captured.current?.businessName).toBe("Kopi Senja"))
	})

	it("passes no business name while the session is loading or missing", async () => {
		mockSession(null)
		await mountLayoutHook()
		expect(captured.current?.businessName).toBeNull()
		await waitFor(() => expect(captured.current?.businessName).toBeNull())
	})

	it("keeps a 200-character business name intact for the card to truncate", async () => {
		const longName = "Kedai ".repeat(34).trim()
		mockSession({
			...ONBOARDED_SESSION,
			business: { ...ONBOARDED_SESSION.business, name: longName },
		})
		await mountLayoutHook()
		await waitFor(() => expect(captured.current?.businessName).toBe(longName))
	})

	it("passes no approvals until their endpoint exists", async () => {
		await mountLayoutHook()
		expect(captured.current?.pendingApprovals).toBe(0)
		expect(captured.current?.isLoggingOut).toBe(false)
	})

	it("signs out on the server, clears every cached query and opens the sign in page", async () => {
		mockSession(ONBOARDED_SESSION)
		const seen = recordBodies("post", "/api/auth/logout", noContent)
		const { captured, router, queryClient } = await mountLayoutHook()
		await waitFor(() => expect(captured.current?.businessName).toBe("Kopi Senja"))
		queryClient.setQueryData(["areas", "list", "coffee"], [1, 2, 3])
		mockSession(null)
		await act(() => captured.current?.onLogout())
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), { timeout: 10_000 })
		expect(seen.bodies).toHaveLength(1)
		expect(seen.headers[0]?.get("content-type")).toBe("application/json")
		expect(queryClient.getQueryData(["areas", "list", "coffee"])).toBeUndefined()
		await waitFor(() => expect(queryClient.getQueryData(authKeys.session) ?? null).toBeNull())
	})

	it("stays on the page and says so when the network drops during logout", async () => {
		mockSession(ONBOARDED_SESSION)
		mockNetworkFailure("post", "/api/auth/logout")
		const { captured, router, queryClient } = await mountLayoutHook()
		await waitFor(() => expect(captured.current?.businessName).toBe("Kopi Senja"))
		queryClient.setQueryData(["areas", "list", "coffee"], [1, 2, 3])
		await act(() => captured.current?.onLogout())
		expect(toastStore.get().items.map((item) => item.title)).toEqual([LOGOUT_FAILED_TOAST_TITLE])
		expect(router.state.location.pathname).toBe("/")
		expect(queryClient.getQueryData(["areas", "list", "coffee"])).toEqual([1, 2, 3])
		expect(queryClient.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
		await waitFor(() => expect(captured.current?.isLoggingOut).toBe(false))
	})

	it("stays on the page and says so when the server fails during logout", async () => {
		mockSession(ONBOARDED_SESSION)
		mockServerError("post", "/api/auth/logout")
		const { captured, router, queryClient } = await mountLayoutHook()
		await waitFor(() => expect(captured.current?.businessName).toBe("Kopi Senja"))
		await act(() => captured.current?.onLogout())
		expect(toastStore.get().items.map((item) => item.title)).toEqual([LOGOUT_FAILED_TOAST_TITLE])
		expect(router.state.location.pathname).toBe("/")
		expect(queryClient.getQueryData(authKeys.session)).toEqual(ONBOARDED_SESSION)
	})

	it("signs out on a second try after the first one failed", async () => {
		mockSession(ONBOARDED_SESSION)
		let calls = 0
		apiServer.use(
			http.post("/api/auth/logout", () => {
				calls += 1
				return calls === 1 ? problemResponse({ status: 500, code: "INTERNAL_ERROR" }) : noContent()
			}),
		)
		const { captured, router, queryClient } = await mountLayoutHook()
		await waitFor(() => expect(captured.current?.businessName).toBe("Kopi Senja"))
		await act(() => captured.current?.onLogout())
		expect(router.state.location.pathname).toBe("/")
		await waitFor(() => expect(captured.current?.isLoggingOut).toBe(false))
		await act(() => captured.current?.onLogout())
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), { timeout: 10_000 })
		expect(calls).toBe(2)
		expect(queryClient.getQueryData(authKeys.session)).toBeNull()
	})

	it("reports a pending logout and sends one request for a double press", async () => {
		let calls = 0
		apiServer.use(
			http.post("/api/auth/logout", async () => {
				calls += 1
				await delay(150)
				return noContent()
			}),
		)
		const { captured, router } = await mountLayoutHook()
		await act(async () => {
			void captured.current?.onLogout()
		})
		await waitFor(() => expect(captured.current?.isLoggingOut).toBe(true))
		await act(async () => {
			void captured.current?.onLogout()
		})
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), { timeout: 10_000 })
		expect(calls).toBe(1)
	})

	it("treats an unauthorized logout as signed out because the server no longer knows the session", async () => {
		apiServer.use(
			http.post("/api/auth/logout", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })),
		)
		const { captured, router } = await mountLayoutHook()
		await act(() => captured.current?.onLogout())
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), { timeout: 10_000 })
	})
})
