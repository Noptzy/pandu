import { screen, within } from "@testing-library/react"
import { resetAssistant } from "@web/components/features/assistant"
import {
	conversation,
	decided,
} from "@web/routes/_authenticated/app/chat/__tests__/chat-fixtures.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { renderPart } from "@web/test-utils/render-part.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { ChatHistory } from "../chat-history.tsx"

setupApiServer()
beforeEach(() => resetAssistant())

function serve(rows: ReturnType<typeof conversation>[], status = 200) {
	apiServer.use(
		http.get("/api/assistant/conversations", () => HttpResponse.json({ data: rows }, { status })),
		http.get("/api/approvals", () => HttpResponse.json({ data: [decided()] })),
	)
}

describe("ChatHistory", { timeout: 20_000 }, () => {
	it("memisahkan percakapan dan izin yang sudah diputuskan", async () => {
		const title = "Bandingkan".repeat(20)
		await renderPart(<ChatHistory onStartOver={vi.fn()} />, title, {
			setup: () => serve([conversation({ title, waiting: true })]),
		})
		const talks = within(screen.getByRole("region", { name: "Percakapan" }))
		expect(talks.getByText(title)).toHaveClass("truncate")
		expect(talks.getByText("Menunggu izinmu")).toBeVisible()
		const past = within(
			await screen.findByRole("region", { name: "Izin yang sudah kamu putuskan" }),
		)
		expect(past.getByText("Simpan Coblong ke daftar incaran")).toBeVisible()
	})

	it("memulai percakapan baru walau riwayat kosong", async () => {
		const onStartOver = vi.fn()
		const { user } = await renderPart(
			<ChatHistory onStartOver={onStartOver} />,
			"Percakapan baru",
			{
				setup: () => serve([]),
			},
		)
		await user.click(screen.getByRole("button", { name: "Percakapan baru" }))
		expect(onStartOver).toHaveBeenCalledOnce()
		expect(screen.queryByRole("region", { name: "Percakapan" })).toBeNull()
	})

	it("menawarkan coba lagi saat riwayat gagal dimuat", async () => {
		const { user } = await renderPart(<ChatHistory onStartOver={vi.fn()} />, "Coba lagi", {
			setup: () => serve([], 403),
		})
		serve([conversation()])
		await user.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(await screen.findByText("Bandingkan Coblong dan Lengkong")).toBeVisible()
	})
})
