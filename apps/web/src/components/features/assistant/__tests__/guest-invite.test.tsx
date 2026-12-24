import { screen } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderPart } from "@web/test-utils/render-part.tsx"
import { describe, expect, it } from "vitest"
import { GuestInvite } from "../guest-invite.tsx"

setupApiServer()

describe("GuestInvite", { timeout: 20_000 }, () => {
	it("menawarkan masuk dan daftar tanpa menyimpan apa pun", async () => {
		await renderPart(
			<GuestInvite title="Daftar gratis dulu, ya" text="Butuh akun." />,
			"Butuh akun.",
		)
		expect(screen.getByRole("region", { name: "Daftar gratis dulu, ya" })).toBeVisible()
		expect(screen.getByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toHaveAttribute("href", "/daftar")
	})
})
