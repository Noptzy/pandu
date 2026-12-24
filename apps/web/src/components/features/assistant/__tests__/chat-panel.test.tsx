import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { resetAssistant } from "../assistant-run.ts"
import { assistantActions } from "../assistant-store.ts"
import { ChatPanel } from "../chat-panel.tsx"
import { dashboardSuggestions } from "../suggestions.ts"
import { APPROVAL_DATA, answer, frame, mockAssistant, PLAN, step } from "./assistant-sse.ts"

setupApiServer()

beforeEach(() => {
	resetAssistant()
	assistantActions.forgetOwner()
})

function setup() {
	renderInRouter(
		<ChatPanel
			variant="page"
			profile={null}
			title="Mau cek apa hari ini?"
			body="Tanya soal lokasi."
			placeholder="Tulis"
			suggestions={dashboardSuggestions(true)}
			onOpenMap={() => undefined}
		/>,
		createTestQueryClient(),
	)
	return userEvent.setup()
}

describe("ChatPanel", () => {
	it("menjalankan contoh permintaan sampai muncul rencana, jawaban, dan persetujuan", async () => {
		mockAssistant([
			PLAN,
			step("s1", "done", "3 kecamatan dinilai"),
			step("s2", "done", "Sebelum menyimpan ke daftar incaran"),
			frame("approval", APPROVAL_DATA),
			answer("Coblong paling cocok."),
		])
		const user = setup()
		expect(await screen.findByRole("heading", { name: "Mau cek apa hari ini?" })).toBeVisible()
		await user.click(screen.getByRole("button", { name: "Susun produksi besok" }))
		expect(await screen.findByText("Coblong paling cocok.")).toBeVisible()
		expect(screen.getByRole("button", { name: /dalam 2 langkah/ })).toBeVisible()
		expect(screen.getByRole("button", { name: "Simpan" })).toBeVisible()
		expect(screen.queryByRole("heading", { name: "Mau cek apa hari ini?" })).toBeNull()
	})

	it("mengajak pengunjung masuk alih-alih menyimpan", async () => {
		mockAssistant([
			frame("signin", { title: "Butuh akun untuk menyimpan", description: "Daftar dulu." }),
			answer("Belum ada yang disimpan."),
		])
		const user = setup()
		await user.type(await screen.findByRole("textbox"), "simpan Coblong{Enter}")
		expect(await screen.findByRole("link", { name: "Daftar gratis" })).toBeVisible()
		expect(screen.queryByRole("button", { name: "Simpan" })).toBeNull()
	})

	it("tidak menampilkan isi galat mentah dari server", async () => {
		apiServer.use(
			http.post("/api/assistant/messages", () =>
				HttpResponse.text("panic: connection refused 10.0.0.1", { status: 500 }),
			),
		)
		const user = setup()
		await user.type(await screen.findByRole("textbox"), "halo{Enter}")
		await waitFor(() => expect(screen.getByRole("alert")).toBeVisible())
		expect(document.body).not.toHaveTextContent("panic")
	})
})
