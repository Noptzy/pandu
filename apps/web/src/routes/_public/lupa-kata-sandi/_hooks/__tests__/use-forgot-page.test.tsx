import { act } from "@testing-library/react"
import { markSent, resetForgot } from "@web/routes/_public/lupa-kata-sandi/_stores/forgot-store.ts"
import { mountHook } from "@web/test-utils/mount-hook"
import { afterEach, describe, expect, it } from "vitest"
import { useForgotPage } from "../use-forgot-page.ts"

afterEach(resetForgot)

describe("useForgotPage", () => {
	it("mengikuti keadaan terkirim dan bisa kembali mengubah email", async () => {
		const hook = await mountHook(useForgotPage)
		expect(hook.value()).toMatchObject({ sent: false, email: "" })
		act(() => markSent("rani@kopisenja.id"))
		expect(hook.value()).toMatchObject({ sent: true, email: "rani@kopisenja.id" })
		act(() => hook.value().editEmail())
		expect(hook.value()).toMatchObject({ sent: false, email: "rani@kopisenja.id" })
	})
})
