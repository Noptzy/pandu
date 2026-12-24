import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mockSession, recordBodies } from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { delay, HttpResponse, http } from "msw"
import { afterEach, beforeEach, describe, expect, it } from "vitest"

setupApiServer()
beforeEach(() => mockSession(null))
afterEach(clearToasts)

const PATH = "/api/auth/forgot-password"
const LOAD = { timeout: 10_000 }

function accepted() {
	return HttpResponse.json({ data: { accepted: true } }, { status: 202 })
}

async function open() {
	const router = renderAt("/lupa-kata-sandi")
	const box = await screen.findByRole("textbox", { name: "Email" }, LOAD)
	return { router, box, user: userEvent.setup() }
}

describe("halaman /lupa-kata-sandi", { timeout: 30_000 }, () => {
	it("mengirim permintaan lalu menampilkan pesan yang sama untuk email apa pun", async () => {
		const seen = recordBodies("post", PATH, accepted)
		const { box, user } = await open()
		await user.type(box, "entah@siapa.id{Enter}")
		expect(await screen.findByRole("heading", { name: "Cek emailmu" })).toBeVisible()
		expect(screen.getByRole("status")).toHaveTextContent("Kalau entah@siapa.id terdaftar")
		expect(seen.bodies).toEqual([{ email: "entah@siapa.id" }])
	})

	it("hanya mengirim satu permintaan saat Enter ditekan berulang", async () => {
		let calls = 0
		apiServer.use(
			http.post(PATH, async () => {
				calls += 1
				await delay(200)
				return accepted()
			}),
		)
		const { box, user } = await open()
		await user.type(box, "rani@kopisenja.id{Enter}{Enter}{Enter}")
		await screen.findByRole("heading", { name: "Cek emailmu" }, LOAD)
		expect(calls).toBe(1)
	})

	it("melupakan email setelah halaman ditinggalkan", async () => {
		recordBodies("post", PATH, accepted)
		const { router, box, user } = await open()
		await user.type(box, "rani@kopisenja.id{Enter}")
		await user.click(await screen.findByRole("link", { name: "Kembali ke halaman masuk" }))
		await waitFor(() => {
			expect(router.state.location.pathname).toBe("/masuk")
			expect(screen.queryByRole("heading", { name: "Cek emailmu" })).toBeNull()
		}, LOAD)
		await router.navigate({ to: "/lupa-kata-sandi" })
		expect(await screen.findByRole("textbox", { name: "Email" }, LOAD)).toHaveValue("")
	})
})
