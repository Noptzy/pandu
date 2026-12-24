import { screen } from "@testing-library/react"
import { clearToasts } from "@web/components/ui"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockServerError, recordBodies } from "@web/test-utils/auth-server"
import { renderPart } from "@web/test-utils/render-part"
import { HttpResponse } from "msw"
import { afterEach, describe, expect, it } from "vitest"
import { DeleteForm } from "../delete-form.tsx"

setupApiServer()
afterEach(clearToasts)

async function open() {
	const view = await renderPart(
		<DeleteForm businessName="Kopi Senja" />,
		"Ketik Kopi Senja persis untuk memastikan",
	)
	return {
		...view,
		box: screen.getByRole("textbox"),
		submit: screen.getByRole("button", { name: "Hapus usaha" }),
	}
}

describe("DeleteForm", () => {
	it("memperingatkan dan mengunci tombol sampai namanya persis", async () => {
		const { user, box, submit } = await open()
		expect(screen.getByText(/Tidak bisa dibatalkan/)).toBeVisible()
		expect(submit).toBeDisabled()
		await user.type(box, "Kopi senja")
		expect(submit).toBeDisabled()
		await user.clear(box)
		await user.type(box, "Kopi Senja")
		expect(submit).toBeEnabled()
	})

	it("tidak mengirim apa pun lewat Enter saat namanya salah", async () => {
		const seen = recordBodies("delete", "/api/business", () => new HttpResponse(null))
		const { user, box } = await open()
		await user.type(box, "Kopi{Enter}")
		expect(seen.bodies).toEqual([])
	})

	it("menyimpan ketikan dan memberi pesan saat server gagal", async () => {
		mockServerError("delete", "/api/business")
		const { user, box } = await open()
		await user.type(box, "Kopi Senja{Enter}")
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(box).toHaveValue("Kopi Senja")
	})
})
