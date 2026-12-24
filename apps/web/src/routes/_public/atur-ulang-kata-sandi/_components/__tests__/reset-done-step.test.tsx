import { screen } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { ResetDoneStep } from "../reset-done-step.tsx"

describe("ResetDoneStep", () => {
	it("memberi tahu semua perangkat sudah keluar dan menawarkan masuk", async () => {
		renderInRouter(<ResetDoneStep />)
		expect(await screen.findByRole("heading", { name: "Kata sandi sudah diganti" })).toBeVisible()
		expect(screen.getByRole("status")).toHaveTextContent("sudah dikeluarkan")
		expect(screen.getByRole("link", { name: "Masuk" })).toHaveAttribute("href", "/masuk")
	})
})
