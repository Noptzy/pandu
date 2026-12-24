import { beforeEach, describe, expect, it } from "vitest"
import {
	answersOf,
	chooseArea,
	chooseCustomers,
	chooseFnbType,
	choosePriceRange,
	chooseStage,
	enterWelcome,
	patchWelcome,
	resetWelcome,
	welcomeStore,
} from "../welcome-store.ts"

beforeEach(resetWelcome)

describe("welcomeStore", () => {
	it("starts at the first step with no answers and the middle price", () => {
		const state = welcomeStore.get()
		expect(state.step).toBe(0)
		expect(answersOf(state)).toEqual({
			stage: null,
			areaId: null,
			fnbType: null,
			customers: [],
			priceRange: "menengah",
		})
		expect(state.errors).toEqual({})
		expect(state.notice).toBeNull()
		expect(state.submitting).toBe(false)
	})

	it("keeps the district when the stage changes between running and branch", () => {
		chooseStage("jalan")
		chooseArea(7)
		chooseStage("cabang")
		expect(welcomeStore.get().areaId).toBe(7)
	})

	it("drops the district and its error when the stage becomes new", () => {
		chooseStage("jalan")
		chooseArea(7)
		patchWelcome({ errors: { areaId: "Pilih kecamatan", stage: "x" } })
		chooseStage("baru")
		const state = welcomeStore.get()
		expect(state.areaId).toBeNull()
		expect(state.errors).toEqual({})
	})

	it("clears only the error of the answer that changed, and the notice", () => {
		patchWelcome({ errors: { fnbType: "a", customers: "b" }, notice: "Gagal" })
		chooseFnbType("kopi")
		expect(welcomeStore.get().errors).toEqual({ customers: "b" })
		expect(welcomeStore.get().notice).toBeNull()
	})

	it("stores customers as given, including an empty list", () => {
		chooseCustomers(["mahasiswa", "keluarga"])
		expect(welcomeStore.get().customers).toEqual(["mahasiswa", "keluarga"])
		chooseCustomers([])
		expect(welcomeStore.get().customers).toEqual([])
	})

	it("changes the price range", () => {
		choosePriceRange("premium")
		expect(welcomeStore.get().priceRange).toBe("premium")
	})

	it("resets everything, including a submit that was in flight", () => {
		patchWelcome({ step: 3, submitting: true, notice: "x" })
		chooseStage("cabang")
		resetWelcome()
		expect(welcomeStore.get()).toMatchObject({
			step: 0,
			stage: null,
			submitting: false,
			notice: null,
		})
	})
})

describe("enterWelcome", () => {
	it("starts empty for a person the store has not seen and remembers who it belongs to", () => {
		patchWelcome({ step: 2, stage: "baru" })
		enterWelcome("pengguna-a")
		expect(welcomeStore.get().step).toBe(0)
		expect(welcomeStore.get().stage).toBeNull()
		expect(welcomeStore.get().ownerId).toBe("pengguna-a")
	})

	it("keeps the answers and the step of the same person who comes back after the session ended", () => {
		enterWelcome("pengguna-a")
		patchWelcome({ step: 2, stage: "baru", fnbType: "kopi", customers: ["mahasiswa"] })
		enterWelcome("pengguna-a")
		const state = welcomeStore.get()
		expect(state.step).toBe(2)
		expect(answersOf(state)).toMatchObject({
			stage: "baru",
			fnbType: "kopi",
			customers: ["mahasiswa"],
		})
	})

	it("clears errors, the notice and a stuck saving flag when the same person comes back", () => {
		enterWelcome("pengguna-a")
		patchWelcome({ errors: { stage: "Pilih" }, notice: "Gagal", submitting: true })
		enterWelcome("pengguna-a")
		const state = welcomeStore.get()
		expect(state.errors).toEqual({})
		expect(state.notice).toBeNull()
		expect(state.submitting).toBe(false)
	})

	it("never hands one person's answers to another person", () => {
		enterWelcome("pengguna-a")
		patchWelcome({ step: 3, stage: "jalan", areaId: 15, fnbType: "makan" })
		enterWelcome("pengguna-b")
		expect(welcomeStore.get().step).toBe(0)
		expect(answersOf(welcomeStore.get())).toMatchObject({
			stage: null,
			areaId: null,
			fnbType: null,
		})
		expect(welcomeStore.get().ownerId).toBe("pengguna-b")
	})

	it("starts over when nobody is known", () => {
		enterWelcome("pengguna-a")
		patchWelcome({ step: 2 })
		enterWelcome(null)
		expect(welcomeStore.get().step).toBe(0)
		expect(welcomeStore.get().ownerId).toBeNull()
	})

	it("forgets the owner when the store is reset after saving", () => {
		enterWelcome("pengguna-a")
		resetWelcome()
		expect(welcomeStore.get().ownerId).toBeNull()
	})
})
