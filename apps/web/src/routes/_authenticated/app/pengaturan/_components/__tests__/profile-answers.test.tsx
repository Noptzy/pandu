import { screen } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { renderPart } from "@web/test-utils/render-part"
import { describe, expect, it } from "vitest"
import { ProfileAnswers } from "../profile-answers.tsx"

setupApiServer()

describe("ProfileAnswers", { timeout: 20_000 }, () => {
	it("menampilkan jawaban sambutan dan jalan untuk mengubahnya", async () => {
		await renderPart(<ProfileAnswers business={SAVED_BUSINESS} />, "Kiaracondong")
		expect(screen.getAllByRole("term")).toHaveLength(5)
		expect(screen.getByRole("link", { name: "Ubah jawaban" })).toHaveAttribute(
			"href",
			"/sambutan?ulang=ya",
		)
	})

	it("menyebut belum ada bila kecamatan tidak dipilih", async () => {
		const business = { ...SAVED_BUSINESS, areaId: null as unknown as number }
		await renderPart(<ProfileAnswers business={business} />, "Belum ada")
		expect(screen.queryByText("Kiaracondong")).toBeNull()
	})
})
