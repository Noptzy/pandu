import { makeController } from "@web/test-utils/fake-controller.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { controllerActions, controllerStore, selectController } from "../map-controller-store.ts"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

beforeEach(() => controllerActions.clear())

describe("controllerStore", () => {
	it("mulai tanpa pengendali peta", () => {
		expect(selectController(controllerStore.get())).toBeNull()
	})

	it("menyimpan pengendali yang siap dan melepasnya saat dibersihkan", () => {
		const controller = makeController()
		controllerActions.set(controller)
		expect(selectController(controllerStore.get())).toBe(controller)
		controllerActions.clear()
		expect(selectController(controllerStore.get())).toBeNull()
	})

	it("mengganti pengendali lama dengan yang baru", () => {
		const first = makeController()
		const second = makeController()
		controllerActions.set(first)
		controllerActions.set(second)
		expect(controllerStore.get().controller).toBe(second)
	})
})
