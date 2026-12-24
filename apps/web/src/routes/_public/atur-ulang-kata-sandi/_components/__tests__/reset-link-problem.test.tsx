import { screen } from "@testing-library/react"
import { RESET_PROBLEMS } from "@web/routes/_public/atur-ulang-kata-sandi/_constants/reset-copy.ts"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { ResetLinkProblem } from "../reset-link-problem.tsx"

describe("ResetLinkProblem", () => {
	it.each([RESET_PROBLEMS.missing, RESET_PROBLEMS.rejected])(
		"menjelaskan $title dan memberi dua jalan keluar",
		async (problem) => {
			renderInRouter(<ResetLinkProblem problem={problem} />)
			expect(await screen.findByRole("heading", { name: problem.title })).toBeVisible()
			expect(screen.getByRole("status")).toHaveTextContent(problem.text)
			expect(screen.getByRole("link", { name: "Minta tautan baru" })).toHaveAttribute(
				"href",
				"/lupa-kata-sandi",
			)
			expect(screen.getByRole("link", { name: "Kembali ke halaman masuk" })).toHaveAttribute(
				"href",
				"/masuk",
			)
		},
	)
})
