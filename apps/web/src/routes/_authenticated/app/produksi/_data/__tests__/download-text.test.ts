import { afterEach, describe, expect, it, vi } from "vitest"
import { downloadText } from "../download-text.ts"

afterEach(() => vi.restoreAllMocks())

describe("downloadText", () => {
	it("mengunduh lewat tautan sementara lalu membersihkannya", () => {
		URL.createObjectURL = vi.fn(() => "blob:contoh")
		URL.revokeObjectURL = vi.fn()
		const click = vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (
			this: HTMLAnchorElement,
		) {
			expect(this.download).toBe("a.csv")
		})
		downloadText("a.csv", "x", "text/csv")
		expect(click).toHaveBeenCalledOnce()
		expect(URL.revokeObjectURL).toHaveBeenCalledWith("blob:contoh")
		expect(document.querySelector("a")).toBeNull()
	})
})
