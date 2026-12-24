import { screen } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { renderPart } from "@web/test-utils/render-part"
import { describe, expect, it } from "vitest"
import { AccountCard } from "../account-card.tsx"

setupApiServer()

describe("AccountCard", () => {
	it("menampilkan nama dan email tanpa isian yang bisa diubah", async () => {
		await renderPart(<AccountCard />, "Rani Lestari", { session: ONBOARDED_SESSION })
		expect(screen.getByRole("heading", { name: "Akun" })).toBeVisible()
		expect(screen.getByText("rani@kopisenja.id")).toBeVisible()
		expect(screen.queryByRole("textbox")).toBeNull()
	})
})
