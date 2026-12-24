import { act, renderHook, waitFor } from "@testing-library/react"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockNetworkFailure, recordBodies } from "@web/test-utils/auth-server"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper"
import { HttpResponse } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"
import {
	ACTIVITY_THROTTLE_MS,
	SESSION_WARNING_AFTER_MS,
	SESSION_WARNING_TOAST,
	useActivityPing,
} from "../use-activity-ping.ts"

setupApiServer()

afterEach(() => {
	clearToasts()
	vi.restoreAllMocks()
})

const START = 1_000_000

function mount() {
	const client = createTestQueryClient()
	const clock = vi.spyOn(Date, "now").mockReturnValue(START)
	const seen = recordBodies(
		"post",
		"/api/auth/activity",
		() => new HttpResponse(null, { status: 204 }),
	)
	const hook = renderHook(() => useActivityPing(), { wrapper: queryWrapper(client) })
	return { client, clock, seen, ...hook }
}

function fire(name: string) {
	act(() => {
		window.dispatchEvent(new Event(name))
	})
}

const settle = () => new Promise((resolve) => setTimeout(resolve, 50))

describe("useActivityPing", () => {
	it("warns five minutes before the idle limit and takes the warning back on activity", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] })
		const { clock, seen } = mount()
		act(() => {
			vi.advanceTimersByTime(SESSION_WARNING_AFTER_MS - 1)
		})
		expect(toastStore.get().items).toHaveLength(0)

		act(() => {
			vi.advanceTimersByTime(1)
		})
		expect(toastStore.get().items[0]?.title).toBe(SESSION_WARNING_TOAST.title)

		clock.mockReturnValue(START + SESSION_WARNING_AFTER_MS)
		fire("pointerdown")
		expect(toastStore.get().items.every((item) => item.closing)).toBe(true)
		vi.useRealTimers()
		await waitFor(() => expect(seen.bodies).toHaveLength(1))
	})

	it("sends nothing while the user does nothing, not even on mount", async () => {
		const { seen } = mount()
		await settle()
		expect(seen.bodies).toHaveLength(0)
	})

	it.each(["pointerdown", "keydown", "wheel", "touchstart"])(
		"counts %s as activity",
		async (name) => {
			const { seen } = mount()
			fire(name)
			await waitFor(() => expect(seen.bodies).toHaveLength(1))
		},
	)

	it("ignores events that do not come from the user", async () => {
		const { seen } = mount()
		fire("focus")
		fire("resize")
		await settle()
		expect(seen.bodies).toHaveLength(0)
	})

	it("sends at most one request per throttle window", async () => {
		const { seen, clock } = mount()
		fire("pointerdown")
		fire("keydown")
		clock.mockReturnValue(START + ACTIVITY_THROTTLE_MS - 1)
		fire("wheel")
		await settle()
		expect(seen.bodies).toHaveLength(1)
		clock.mockReturnValue(START + ACTIVITY_THROTTLE_MS)
		fire("keydown")
		await waitFor(() => expect(seen.bodies).toHaveLength(2))
	})

	it("still hears an event whose propagation a component stopped", async () => {
		const { seen } = mount()
		const button = document.createElement("button")
		button.addEventListener("pointerdown", (event) => event.stopPropagation())
		document.body.append(button)
		act(() => {
			button.dispatchEvent(new Event("pointerdown", { bubbles: true }))
		})
		await waitFor(() => expect(seen.bodies).toHaveLength(1))
		button.remove()
	})

	it("stops listening once unmounted", async () => {
		const { seen, unmount } = mount()
		unmount()
		fire("pointerdown")
		await settle()
		expect(seen.bodies).toHaveLength(0)
	})

	it("stays silent when the network is down", async () => {
		const { client } = mount()
		mockNetworkFailure("post", "/api/auth/activity")
		fire("pointerdown")
		await waitFor(() => expect(client.isMutating()).toBe(0))
		expect(toastStore.get().items).toHaveLength(0)
	})
})
