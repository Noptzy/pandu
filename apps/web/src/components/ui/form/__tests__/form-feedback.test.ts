import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { afterEach, describe, expect, it, vi } from "vitest"
import {
	applyServerFeedback,
	focusField,
	INVALID_FIELDS_HINT,
	invalidFieldNames,
	reportInvalidFields,
} from "../form-feedback.ts"

afterEach(() => {
	clearToasts()
	document.body.innerHTML = ""
})

function meta(errors: unknown[]) {
	return { errors }
}

function formWith(fieldMeta: Record<string, { errors: unknown[] } | undefined>) {
	return { state: { fieldMeta } }
}

function mountInputs(...names: string[]) {
	document.body.innerHTML = names.map((name) => `<input name="${name}">`).join("")
}

describe("invalidFieldNames", () => {
	it("lists the fields with errors in the given order", () => {
		const form = formWith({ b: meta(["x"]), a: meta(["y"]), c: meta([]) })
		expect(invalidFieldNames(form, ["a", "b", "c"])).toEqual(["a", "b"])
	})

	it("ignores unknown and unmounted fields", () => {
		expect(invalidFieldNames(formWith({ a: undefined }), ["a", "zzz"])).toEqual([])
	})
})

describe("focusField", () => {
	it("focuses the element with that name", () => {
		mountInputs("email", "password")
		focusField("password")
		expect(document.activeElement).toHaveAttribute("name", "password")
	})

	it("does nothing for a missing field", () => {
		mountInputs("email")
		expect(() => focusField("nope")).not.toThrow()
	})
})

describe("reportInvalidFields", () => {
	it("toasts the count, focuses the first invalid field in order", () => {
		mountInputs("email", "password")
		const form = formWith({ email: meta(["a"]), password: meta(["b"]) })
		reportInvalidFields(form, ["email", "password"])
		expect(toastStore.get().items).toMatchObject([
			{ kind: "danger", title: "Periksa 2 isian", text: INVALID_FIELDS_HINT },
		])
		expect(document.activeElement).toHaveAttribute("name", "email")
	})

	it("focuses the later field when only it is invalid", () => {
		mountInputs("email", "password")
		reportInvalidFields(formWith({ email: meta([]), password: meta(["b"]) }), ["email", "password"])
		expect(toastStore.get().items[0]?.title).toBe("Periksa 1 isian")
		expect(document.activeElement).toHaveAttribute("name", "password")
	})

	it("stays quiet when nothing is invalid", () => {
		reportInvalidFields(formWith({ email: meta([]) }), ["email"])
		expect(toastStore.get().items).toHaveLength(0)
	})
})

describe("applyServerFeedback", () => {
	it("hands the field errors and the general message to the form and focuses the first field", () => {
		mountInputs("name", "email", "password")
		const setErrorMap = vi.fn()
		applyServerFeedback({ setErrorMap }, { fields: { password: "P", email: "E" }, message: "M" }, [
			"name",
			"email",
			"password",
		])
		expect(setErrorMap).toHaveBeenCalledExactlyOnceWith({
			onSubmit: { form: "M", fields: { password: "P", email: "E" } },
		})
		expect(document.activeElement).toHaveAttribute("name", "email")
	})

	it("sends no general message when there is none and does not focus without field errors", () => {
		mountInputs("email")
		const setErrorMap = vi.fn()
		applyServerFeedback({ setErrorMap }, { fields: {}, message: "Layanan sedang bermasalah." }, [
			"email",
		])
		expect(setErrorMap).toHaveBeenCalledWith({
			onSubmit: { form: "Layanan sedang bermasalah.", fields: {} },
		})
		expect(document.activeElement).toBe(document.body)
		applyServerFeedback({ setErrorMap }, { fields: { email: "E" }, message: null }, ["email"])
		expect(setErrorMap).toHaveBeenLastCalledWith({
			onSubmit: { form: undefined, fields: { email: "E" } },
		})
	})

	it("copies the fields so later changes to the feedback do not leak into the form", () => {
		const setErrorMap = vi.fn()
		const fields: Record<string, string> = { email: "E" }
		applyServerFeedback({ setErrorMap }, { fields, message: null }, ["email"])
		fields.email = "changed"
		expect(setErrorMap.mock.calls[0]?.[0].onSubmit.fields).toEqual({ email: "E" })
	})
})
