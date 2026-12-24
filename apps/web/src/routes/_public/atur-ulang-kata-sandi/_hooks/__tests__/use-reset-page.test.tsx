import { act } from "@testing-library/react"
import { RESET_PROBLEMS } from "@web/routes/_public/atur-ulang-kata-sandi/_constants/reset-copy.ts"
import {
	finishReset,
	openResetLink,
	rejectResetLink,
	resetPasswordReset,
} from "@web/routes/_public/atur-ulang-kata-sandi/_stores/reset-store.ts"
import { mountHook } from "@web/test-utils/mount-hook"
import { afterEach, describe, expect, it } from "vitest"
import { useResetPage } from "../use-reset-page.ts"

afterEach(resetPasswordReset)

describe("useResetPage", () => {
	it("menyatakan tautan tidak lengkap tanpa token", async () => {
		const hook = await mountHook(useResetPage)
		expect(hook.value()).toEqual({
			showForm: false,
			showDone: false,
			problem: RESET_PROBLEMS.missing,
		})
	})

	it("menampilkan isian, penolakan, lalu selesai", async () => {
		openResetLink("abc")
		const hook = await mountHook(useResetPage)
		expect(hook.value()).toEqual({ showForm: true, showDone: false, problem: null })
		act(() => rejectResetLink())
		expect(hook.value()).toEqual({
			showForm: false,
			showDone: false,
			problem: RESET_PROBLEMS.rejected,
		})
		act(() => finishReset())
		expect(hook.value()).toEqual({ showForm: false, showDone: true, problem: null })
	})
})
