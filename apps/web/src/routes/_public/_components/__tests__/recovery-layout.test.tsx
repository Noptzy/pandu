import { screen } from "@testing-library/react"
import { RECOVERY_ART } from "@web/components/features/auth"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { RecoveryLayout } from "../recovery-layout.tsx"

setupApiServer()

describe("RecoveryLayout", () => {
	it("memakai tata letak halaman masuk dengan pesan yang menenangkan", async () => {
		renderInRouter(
			<RecoveryLayout>
				<h1>Isi halaman</h1>
			</RecoveryLayout>,
		)
		expect(await screen.findByRole("heading", { level: 1, name: "Isi halaman" })).toBeVisible()
		expect(screen.getByRole("button", { name: /mode/i })).toBeInTheDocument()
		expect(screen.getByRole("link", { name: "PANDU, ke halaman depan" })).toBeInTheDocument()
		expect(screen.getByText(RECOVERY_ART.title)).toBeInTheDocument()
	})
})
