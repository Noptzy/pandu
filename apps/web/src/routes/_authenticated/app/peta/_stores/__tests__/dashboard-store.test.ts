import { beforeEach, describe, expect, it } from "vitest"
import { DASHBOARD_LAYERS, dashboardActions, dashboardStore } from "../dashboard-store.ts"

beforeEach(dashboardActions.reset)

describe("dashboardStore", () => {
	it("memulai dengan lapisan seperti prototipe", () => {
		expect(DASHBOARD_LAYERS).toMatchObject({
			kafe: true,
			resto: true,
			kudapan: false,
			kampus: true,
		})
	})

	it("mengingat lapisan tetapi membuang keadaan sementara saat halaman ditinggalkan", () => {
		dashboardActions.setLayer("mal", true)
		dashboardActions.toggleLayers()
		dashboardActions.closePanel()
		dashboardActions.setSearchText("cob")
		dashboardActions.askRemoval({ id: "w-1", areaName: "Coblong" })

		dashboardActions.leave()

		expect(dashboardStore.get()).toMatchObject({
			layersOpen: false,
			panelClosed: false,
			searchText: "",
			removal: null,
		})
		expect(dashboardStore.get().layers.mal).toBe(true)
	})

	it("membuka panel lagi dan membatalkan penghapusan", () => {
		dashboardActions.closePanel()
		dashboardActions.askRemoval({ id: "w-1", areaName: "Coblong" })
		dashboardActions.openPanel()
		dashboardActions.dismissRemoval()
		expect(dashboardStore.get()).toMatchObject({ panelClosed: false, removal: null })
	})
})
