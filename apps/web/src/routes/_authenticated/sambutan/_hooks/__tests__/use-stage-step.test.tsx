import { act } from "@testing-library/react"
import {
	chooseStage,
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { mountHook } from "@web/test-utils/mount-hook"
import { beforeEach, describe, expect, it } from "vitest"
import { useStageStep } from "../use-stage-step.ts"

beforeEach(resetWelcome)

describe("useStageStep", { timeout: 20_000 }, () => {
	it("offers the three stages with nothing chosen and the district hidden", async () => {
		const hook = await mountHook(useStageStep)
		expect(hook.value().items.map((item) => item.value)).toEqual(["baru", "jalan", "cabang"])
		expect(hook.value().value).toBeNull()
		expect(hook.value().showArea).toBe(false)
	})

	it.each([
		["baru", false],
		["jalan", true],
		["cabang", true],
	] as const)("shows the district for %s: %s", async (stage, shown) => {
		const hook = await mountHook(useStageStep)
		act(() => hook.value().onChange(stage))
		expect(hook.value().value).toBe(stage)
		expect(hook.value().showArea).toBe(shown)
	})

	it("ignores a word that is not a stage", async () => {
		const hook = await mountHook(useStageStep)
		act(() => hook.value().onChange("__proto__"))
		expect(welcomeStore.get().stage).toBeNull()
	})

	it("passes on the inline error", async () => {
		const hook = await mountHook(useStageStep)
		act(() => welcomeStore.setState((state) => ({ ...state, errors: { stage: "Pilih" } })))
		expect(hook.value().error).toBe("Pilih")
		act(() => chooseStage("baru"))
		expect(hook.value().error).toBeUndefined()
	})
})
