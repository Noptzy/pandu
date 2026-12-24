import { describe, expect, it } from "vitest"
import { PANEL_KIND } from "../panel-kind.ts"

describe("PANEL_KIND", () => {
	it("memiliki empat tampilan panel kanan dengan nilai sama dengan kuncinya", () => {
		expect(PANEL_KIND).toEqual({
			empty: "empty",
			missing: "missing",
			detail: "detail",
			compare: "compare",
		})
	})
})
