import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { assistantActions } from "@web/components/features/assistant"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { afterEach, describe, expect, it } from "vitest"
import { ChatSection } from "../chat-section.tsx"

setupApiServer()

afterEach(() => assistantActions.clear())

describe("ChatSection", () => {
	it("menampilkan chat siap pakai dan mengirim contoh pertanyaan ke sana", async () => {
		const user = userEvent.setup()
		renderInRouter(<ChatSection />, createTestQueryClient())
		expect(await screen.findByPlaceholderText("Tanya soal lokasi di Bandung")).toBeInTheDocument()
		await user.click(screen.getByRole("button", { name: /Kenapa Kiaracondong/ }))
		expect(
			await screen.findByText("Kenapa Kiaracondong skornya paling tinggi?", { selector: "p" }),
		).toBeVisible()
	})
})
