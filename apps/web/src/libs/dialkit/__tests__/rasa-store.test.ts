import { afterEach, describe, expect, it } from "vitest"
import { RASA_DEFAULTS } from "../rasa.ts"
import { rasaStore, resetRasa, setRasa } from "../rasa-store.ts"

afterEach(resetRasa)

describe("rasaStore", () => {
	it("dimulai dari nilai bawaan", () => {
		expect(rasaStore.get()).toEqual(RASA_DEFAULTS)
	})

	it("mengganti seluruh nilai lewat setRasa", () => {
		const next = { ...RASA_DEFAULTS, orb: { ...RASA_DEFAULTS.orb, aliran: 40 } }
		setRasa(next)
		expect(rasaStore.get().orb.aliran).toBe(40)
		expect(rasaStore.get().orb.tubuh).toBe(RASA_DEFAULTS.orb.tubuh)
	})

	it("mengembalikan nilai bawaan lewat resetRasa", () => {
		setRasa({ ...RASA_DEFAULTS, orb: { ...RASA_DEFAULTS.orb, aliran: 8 } })
		resetRasa()
		expect(rasaStore.get()).toEqual(RASA_DEFAULTS)
	})

	it("tidak mengubah nilai bawaan saat nilai diganti", () => {
		setRasa({ ...RASA_DEFAULTS, orb: { ...RASA_DEFAULTS.orb, aliran: 1 } })
		expect(RASA_DEFAULTS.orb.aliran).toBe(0.6)
	})

	it("memberi tahu pelanggan setiap kali nilai berubah", () => {
		const seen: number[] = []
		const subscription = rasaStore.subscribe((state) => seen.push(state.orb.aliran))
		setRasa({ ...RASA_DEFAULTS, orb: { ...RASA_DEFAULTS.orb, aliran: 30 } })
		resetRasa()
		subscription.unsubscribe()
		expect(seen).toEqual([30, 0.6])
	})
})
