import { describe, expect, it } from "vitest"
import * as barrel from "../index.ts"

describe("form kit barrel", () => {
	it("exposes the kit, the context hooks and the feedback helpers and nothing more", () => {
		expect(Object.keys(barrel).sort()).toEqual(
			[
				"INVALID_FIELDS_HINT",
				"StepForm",
				"applyServerFeedback",
				"fieldContext",
				"fieldErrorMessage",
				"focusField",
				"formContext",
				"invalidFieldNames",
				"reportInvalidFields",
				"useAppForm",
				"useFieldContext",
				"useFieldView",
				"useFormContext",
				"withForm",
			].sort(),
		)
	})
})
