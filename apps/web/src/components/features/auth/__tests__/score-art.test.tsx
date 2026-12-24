import { screen, waitFor, within } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { ART_LABEL, ART_MAP_LABEL, LOGIN_ART } from "../art-copy.ts"
import { ScoreArt } from "../score-art.tsx"

setupApiServer()

async function mount() {
	renderInRouter(<ScoreArt copy={LOGIN_ART} />, createTestQueryClient())
	return screen.findByRole("complementary", { name: ART_LABEL })
}

describe("ScoreArt", () => {
	it("menampilkan peta dan tiga kecamatan teratas dari server", async () => {
		const panel = await mount()
		expect(within(panel).getByRole("img", { name: ART_MAP_LABEL })).toBeInTheDocument()
		await waitFor(() => expect(within(panel).getAllByRole("listitem")).toHaveLength(3))
		expect(within(panel).getAllByRole("listitem")[0]).toHaveTextContent("Kiaracondong")
	})

	it("menyisakan judul dan peta saat skor gagal dimuat", async () => {
		mockServerError("get", "/api/areas")
		const panel = await mount()
		expect(within(panel).getByText(LOGIN_ART.title)).toBeInTheDocument()
		expect(within(panel).queryAllByRole("listitem")).toHaveLength(0)
	})
})
