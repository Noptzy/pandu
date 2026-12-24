import { beforeEach, describe, expect, it } from "vitest"
import { landingActions, landingStore } from "../landing-store.ts"

beforeEach(() => landingActions.reset())

describe("landingStore", () => {
	it("mulai dari kedai kopi tanpa kecamatan pilihan", () => {
		expect(landingStore.get()).toEqual({
			profile: "kopi",
			areaId: null,
			draft: "",
			orb: "idle",
			question: undefined,
		})
	})

	it("menyimpan pilihan dan kembali ke awal saat direset", () => {
		landingActions.setProfile("makan")
		landingActions.pickArea(7)
		landingActions.write("kopi")
		landingActions.setOrb("listening")
		landingActions.ask("Di mana?")
		expect(landingStore.get()).toMatchObject({ profile: "makan", areaId: 7, question: "Di mana?" })
		landingActions.reset()
		expect(landingStore.get()).toMatchObject({ areaId: null, draft: "", orb: "idle" })
	})

	it("menganggap profil yang tidak dikenal sebagai kedai kopi", () => {
		landingActions.setProfile("makan")
		landingActions.setProfile("aneh")
		expect(landingStore.get().profile).toBe("kopi")
	})
})
