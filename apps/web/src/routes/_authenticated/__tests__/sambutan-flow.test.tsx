import { screen, waitFor, within } from "@testing-library/react"
import { ApiError } from "@web/libs/api"
import { startSession } from "@web/libs/auth"
import {
	patchWelcome,
	resetWelcome,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { heading, next, openWelcome, recordSave } from "@web/test-utils/render-welcome"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { beforeEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

beforeEach(resetWelcome)

beforeEach(resetWelcome)

describe("alur rute /sambutan", { timeout: 30_000 }, () => {
	it("goes back and keeps every answer", async () => {
		const { user } = await openWelcome()
		await user.click(screen.getByRole("radio", { name: /Baru mau buka/ }))
		await next(user)
		await heading(1)
		await user.click(screen.getByRole("radio", { name: "Roti dan kue" }))
		await next(user)
		await heading(2)
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		await heading(1)
		expect(screen.getByRole("radio", { name: "Roti dan kue" })).toBeChecked()
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		await heading(0)
		expect(screen.getByRole("radio", { name: /Baru mau buka/ })).toBeChecked()
		expect(screen.queryByRole("button", { name: "Kembali" })).toBeNull()
	})

	it("saves the general answers when the user skips", async () => {
		const saved = recordSave()
		const { router, user } = await openWelcome()
		await user.click(screen.getByRole("button", { name: "Lewati, pakai pengaturan umum" }))
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		expect(saved.bodies[0]).toEqual({
			name: "Kopi Senja",
			stage: "baru",
			areaId: null,
			fnbType: "kopi",
			customers: [],
			priceRange: "menengah",
		})
	})

	it("starts over from the first step when the page is entered again", async () => {
		patchWelcome({ step: 2, fnbType: "kopi", stage: "baru" })
		mockSession(ONBOARDED_SESSION)
		mockSession(null)
		mockSession({ ...ONBOARDED_SESSION, onboarded: false })
		mockThirtyAreas()
		renderAt("/sambutan")
		await heading(0)
		expect(
			screen.getAllByRole("radio").every((radio) => !(radio as HTMLInputElement).checked),
		).toBe(true)
	})

	it("sends a user who is already onboarded to the dashboard", async () => {
		mockSession(ONBOARDED_SESSION)
		mockThirtyAreas()
		const router = renderAt("/sambutan")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		expect(within(document.body).queryByRole("heading", { name: STEP_ONE })).toBeNull()
	})

	it("sends a visitor without a session to the login page", async () => {
		mockThirtyAreas()
		const router = renderAt("/sambutan")
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), { timeout: 10_000 })
		expect(router.state.location.search).toEqual({ redirect: "/sambutan" })
		expect(apiServer).toBeDefined()
	})

	it("moves on when Enter is pressed on a chosen answer", async () => {
		const { user } = await openWelcome()
		await user.click(screen.getByRole("radio", { name: /Baru mau buka/ }))
		await user.keyboard("{Enter}")
		await heading(1)
	})

	it("marks the group invalid and links it to its message when an answer is missing", async () => {
		const { user } = await openWelcome()
		await next(user)
		const group = await screen.findByRole("radiogroup")
		expect(group).toHaveAttribute("aria-invalid", "true")
		expect(group).toHaveAccessibleDescription("Pilih salah satu dari tiga pilihan")
	})

	describe("saat sesi habis di tengah pertanyaan", () => {
		async function expireOnType() {
			const { router, user } = await openWelcome()
			await user.click(screen.getByRole("radio", { name: /Baru mau buka/ }))
			await next(user)
			await heading(1)
			await user.click(screen.getByRole("radio", { name: "Roti dan kue" }))
			const queryClient = router.options.context.queryClient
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
				timeout: 10_000,
			})
			expect(router.state.location.search).toEqual({ redirect: "/sambutan" })
			await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" })
			return { router, queryClient }
		}

		it("tidak menghilangkan jawaban saat orang yang sama masuk lagi", async () => {
			const { router, queryClient } = await expireOnType()
			startSession(queryClient, FRESH_SESSION)
			await router.navigate({ href: "/sambutan" })
			await heading(1)
			expect(screen.getByRole("radio", { name: "Roti dan kue" })).toBeChecked()
		})

		it("tidak mewariskan jawaban kepada orang lain yang masuk di tab yang sama", async () => {
			const { router, queryClient } = await expireOnType()
			startSession(queryClient, {
				...FRESH_SESSION,
				user: { ...FRESH_SESSION.user, id: "0c9f1d62-77aa-4c0e-9b3e-6a1d2f4e8b55" },
			})
			await router.navigate({ href: "/sambutan" })
			await heading(0)
			expect(
				screen.getAllByRole("radio").some((radio) => (radio as HTMLInputElement).checked),
			).toBe(false)
		})
	})
})

const STEP_ONE = "Usahamu sekarang di tahap mana?"
