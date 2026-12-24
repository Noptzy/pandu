import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import {
	EMAIL,
	MAP_MOCK,
	passwordBox,
	STRONG_PASSWORD,
	sessionResponse,
} from "@web/routes/_public/__tests__/auth-page-helpers.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { recordBodies } from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { describe, expect, it, vi } from "vitest"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

const LOGIN = "/api/auth/login"
const emailBox = () => screen.findByRole("textbox", { name: "Email" })

describe("useLoginForm", { timeout: 20_000 }, () => {
	it("mengirim email dan kata sandi sekaligus lalu membuka chat", async () => {
		const sent = recordBodies("post", LOGIN, () => sessionResponse())
		const user = userEvent.setup()
		const router = renderAt("/masuk")
		await user.type(await emailBox(), `  ${EMAIL} `)
		await user.type(passwordBox(), `${STRONG_PASSWORD}{Enter}`)
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		expect(sent.bodies).toEqual([{ email: EMAIL, password: STRONG_PASSWORD }])
	})

	it("mengantar pemilik baru ke sambutan dulu", async () => {
		recordBodies("post", LOGIN, () => sessionResponse(FRESH_SESSION))
		const user = userEvent.setup()
		const router = renderAt("/masuk")
		await user.type(await emailBox(), EMAIL)
		await user.type(passwordBox(), `${STRONG_PASSWORD}{Enter}`)
		await waitFor(() => expect(router.state.location.pathname).toBe("/sambutan"), {
			timeout: 10_000,
		})
	})

	it("kembali ke halaman yang tadi diminta", async () => {
		recordBodies("post", LOGIN, () => sessionResponse())
		const user = userEvent.setup()
		const router = renderAt("/masuk?redirect=%2Fapp%2Fproduksi")
		await user.type(await emailBox(), EMAIL)
		await user.type(passwordBox(), `${STRONG_PASSWORD}{Enter}`)
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/produksi"), {
			timeout: 10_000,
		})
	})

	it("tidak mengirim isian kosong dan memindahkan fokus ke email", async () => {
		const sent = recordBodies("post", LOGIN, () => sessionResponse())
		const user = userEvent.setup()
		renderAt("/masuk")
		await emailBox()
		await user.click(screen.getByRole("button", { name: "Masuk" }))
		await waitFor(async () => expect(await emailBox()).toHaveFocus())
		expect(sent.bodies).toHaveLength(0)
	})

	it("membawa tujuan ke tautan daftar", async () => {
		renderAt("/masuk?redirect=%2Fapp%2Fpeta")
		expect(await screen.findByRole("link", { name: "Daftar gratis" })).toHaveAttribute(
			"href",
			"/daftar?redirect=%2Fapp%2Fpeta",
		)
	})
})
