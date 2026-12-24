import { useSelector } from "@tanstack/react-store"
import { act, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { Suspense } from "react"
import { afterEach, describe, expect, it } from "vitest"
import { assistantActions, assistantStore } from "../assistant-store.ts"
import { GuestSave } from "../guest-save.tsx"
import { mapOf } from "./turn-samples.ts"

setupApiServer()

afterEach(() => act(() => assistantActions.clear()))

function Probe() {
	const turn = useSelector(assistantStore, (state) => state.turns[0])
	return turn ? <GuestSave turn={turn} /> : null
}

async function setup() {
	mockCompare()
	const id = assistantActions.begin("Bandingkan")
	assistantActions.update(id, (turn) => ({ ...turn, map: mapOf(1, [1, 2, 3]) }))
	renderInRouter(
		<Suspense>
			<Probe />
		</Suspense>,
		createTestQueryClient(),
	)
	const save = await screen.findByRole("button", { name: "Simpan" })
	return { save, user: userEvent.setup() }
}

describe("GuestSave", () => {
	it("mengajak daftar, tidak pura-pura menyimpan", async () => {
		const { save, user } = await setup()
		await user.click(save)
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toHaveAttribute("href", "/daftar")
		expect(screen.getByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
	})

	it("menerima penolakan tanpa bertanya lagi", async () => {
		const { user } = await setup()
		await user.click(screen.getByRole("button", { name: "Jangan simpan" }))
		expect(screen.getByRole("status")).toHaveTextContent("Tidak disimpan")
		expect(screen.queryByRole("button")).toBeNull()
	})
})
