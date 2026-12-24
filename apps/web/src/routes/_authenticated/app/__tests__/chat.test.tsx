import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { assistantActions, resetAssistant } from "@web/components/features/assistant"
import {
	answer,
	mockAssistant,
} from "@web/components/features/assistant/__tests__/assistant-sse.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { mockSession } from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { mockHome } from "../ringkasan/__tests__/home-fixtures.ts"

setupApiServer()

const WAIT = { timeout: 15_000 }

beforeEach(() => {
	resetAssistant()
	assistantActions.forgetOwner()
	mockSession(ONBOARDED_SESSION)
	mockHome()
	apiServer.use(http.get("/api/assistant/conversations", () => HttpResponse.json({ data: [] })))
})

describe("halaman Chat", { timeout: 30_000 }, () => {
	it("langsung siap dipakai: sapaan, contoh pertanyaan, dan kotak tulis", async () => {
		renderAt("/app/chat")
		expect(
			await screen.findByRole("heading", { level: 2, name: /Mau cek apa hari ini/ }, WAIT),
		).toBeVisible()
		expect(screen.getByRole("textbox", { name: "Tulis pertanyaan untuk asisten" })).toBeEnabled()
		expect(screen.getByRole("complementary", { name: "Riwayat percakapan" })).toBeInTheDocument()
	})

	it("menjalankan pertanyaan dari alamat lalu membersihkan alamatnya", async () => {
		mockAssistant([answer("Rencana siap")])
		const router = renderAt("/app/chat?tanya=Susun%20produksi%20besok")
		expect(await screen.findByText(/Rencana/, undefined, WAIT)).toBeVisible()
		expect(router.state.location.searchStr).toBe("")
	})

	it("membuka riwayat di laci untuk HP", async () => {
		renderAt("/app/chat")
		const user = userEvent.setup()
		await user.click(await screen.findByRole("button", { name: "Riwayat" }, WAIT))
		expect(await screen.findByRole("dialog", { name: "Riwayat percakapan" })).toBeVisible()
	})
})
