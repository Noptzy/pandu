import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { RASA, RASA_DEFAULTS } from "../rasa.ts"
import { rasaStore, resetRasa } from "../rasa-store.ts"

const calls = vi.hoisted(() => ({
	order: [] as string[],
	listener: undefined as undefined | ((values: unknown) => void),
	rootOptions: undefined as unknown,
	dialArgs: undefined as unknown,
}))

vi.mock("dialkit/vanilla/styles.css", () => ({}))
vi.mock("dialkit/vanilla", () => ({
	createDialRoot: vi.fn((options: unknown) => {
		calls.rootOptions = options
		return { destroy: () => calls.order.push("root.destroy") }
	}),
	createDialKit: vi.fn((...args: unknown[]) => {
		calls.dialArgs = args
		return {
			subscribe: (listener: (values: unknown) => void) => {
				calls.listener = listener
				return () => calls.order.push("unsubscribe")
			},
			destroy: () => calls.order.push("dial.destroy"),
		}
	}),
}))

const { mountRasaDialKit } = await import("../rasa-dialkit.ts")

beforeEach(() => {
	calls.order.length = 0
	calls.listener = undefined
})

afterEach(resetRasa)

describe("mountRasaDialKit", () => {
	it("membuka panel di kanan bawah dalam keadaan tertutup", () => {
		mountRasaDialKit()
		expect(calls.rootOptions).toEqual({ position: "bottom-right", defaultOpen: false })
	})

	it("mendaftarkan konfigurasi rasa dengan id yang tetap", () => {
		mountRasaDialKit()
		expect(calls.dialArgs).toEqual(["Rasa landing", RASA, { id: "rasa-landing" }])
	})

	it("meneruskan setiap perubahan panel ke penyimpanan rasa", () => {
		mountRasaDialKit()
		const next = { ...RASA_DEFAULTS, orb: { ...RASA_DEFAULTS.orb, aliran: 36 } }
		calls.listener?.(next)
		expect(rasaStore.get().orb.aliran).toBe(36)
	})

	it("membereskan langganan, panel, lalu akar saat dilepas", () => {
		const unmount = mountRasaDialKit()
		unmount()
		expect(calls.order).toEqual(["unsubscribe", "dial.destroy", "root.destroy"])
	})
})
