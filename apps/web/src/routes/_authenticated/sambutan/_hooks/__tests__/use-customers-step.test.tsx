import { act } from "@testing-library/react"
import {
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { mountHook } from "@web/test-utils/mount-hook"
import { beforeEach, describe, expect, it } from "vitest"
import { useCustomersStep } from "../use-customers-step.ts"

beforeEach(resetWelcome)

describe("useCustomersStep", { timeout: 20_000 }, () => {
	it("starts with no customers and the middle price", async () => {
		const hook = await mountHook(useCustomersStep)
		expect(hook.value().customers).toEqual([])
		expect(hook.value().priceRange).toBe("menengah")
		expect(hook.value().customerItems).toHaveLength(4)
		expect(hook.value().priceItems).toHaveLength(3)
	})

	it("stores the chosen customers and drops words it does not know", async () => {
		const hook = await mountHook(useCustomersStep)
		act(() => hook.value().onCustomers(["mahasiswa", "bukan", "wisatawan"]))
		expect(hook.value().customers).toEqual(["mahasiswa", "wisatawan"])
		act(() => hook.value().onCustomers([]))
		expect(hook.value().customers).toEqual([])
	})

	it("stores the chosen price and ignores an unknown one", async () => {
		const hook = await mountHook(useCustomersStep)
		act(() => hook.value().onPrice("premium"))
		expect(hook.value().priceRange).toBe("premium")
		act(() => hook.value().onPrice("gratis"))
		expect(welcomeStore.get().priceRange).toBe("premium")
	})

	it("shows the server errors for both questions", async () => {
		const hook = await mountHook(useCustomersStep)
		act(() =>
			welcomeStore.setState((state) => ({
				...state,
				errors: { customers: "Pilih ulang", priceRange: "Pilih harga" },
			})),
		)
		expect(hook.value().customersError).toBe("Pilih ulang")
		expect(hook.value().priceError).toBe("Pilih harga")
	})
})
