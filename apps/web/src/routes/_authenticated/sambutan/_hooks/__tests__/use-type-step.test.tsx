import { act } from "@testing-library/react"
import {
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { mountHook } from "@web/test-utils/mount-hook"
import { beforeEach, describe, expect, it } from "vitest"
import { useTypeStep } from "../use-type-step.ts"

beforeEach(resetWelcome)

describe("useTypeStep", { timeout: 20_000 }, () => {
	it("has no note until a type is chosen", async () => {
		const hook = await mountHook(useTypeStep)
		expect(hook.value().items).toHaveLength(6)
		expect(hook.value().note).toBeNull()
	})

	it.each([
		["kopi", "Skor memakai profil kedai kopi: pesaing dihitung dari kafe dalam radius 1 km"],
		["minuman", "Skor memakai profil kedai kopi: pesaing dihitung dari kafe dalam radius 1 km"],
		[
			"online",
			"Skor memakai profil warung makan: pesaing dihitung dari restoran dan warung makan dalam radius 1 km",
		],
	] as const)("explains the profile for %s", async (type, note) => {
		const hook = await mountHook(useTypeStep)
		act(() => hook.value().onChange(type))
		expect(hook.value().value).toBe(type)
		expect(hook.value().note).toBe(note)
	})

	it("ignores an unknown type", async () => {
		const hook = await mountHook(useTypeStep)
		act(() => hook.value().onChange("pabrik"))
		expect(welcomeStore.get().fnbType).toBeNull()
	})
})
