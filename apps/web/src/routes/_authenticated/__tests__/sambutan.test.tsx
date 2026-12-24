import { screen, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server"
import {
	chooseDistrict,
	heading,
	next,
	openWelcome,
	recordSave,
} from "@web/test-utils/render-welcome"
import { describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

describe("rute /sambutan", { timeout: 30_000 }, () => {
	it("walks a new business through all steps and saves null as the area", async () => {
		const saved = recordSave()
		const { router, user } = await openWelcome()
		await user.click(screen.getByRole("radio", { name: /Baru mau buka/ }))
		expect(screen.queryByRole("button", { name: /Kecamatan lokasi/ })).toBeNull()
		await next(user)
		await heading(1)
		await user.click(screen.getByRole("radio", { name: "Kedai kopi" }))
		await next(user)
		await heading(2)
		await next(user, "Lihat hasil")
		await heading(3)
		expect(
			screen.getByText(/Tiga area teratas untuk kedai kopi: Kiaracondong \(70\)/),
		).toBeVisible()
		await next(user, "Mulai pakai PANDU")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		expect(saved.bodies).toEqual([
			{
				name: "Kopi Senja",
				stage: "baru",
				areaId: null,
				fnbType: "kopi",
				customers: [],
				priceRange: "menengah",
			},
		])
		expect(saved.headers[0]?.get("content-type")).toContain("application/json")
	})

	it("sends the district for a running business and shows its score on the summary", async () => {
		const saved = recordSave()
		const { router, user } = await openWelcome()
		await user.click(screen.getByRole("radio", { name: /^Sudah jalan Aku mau memantau/ }))
		await chooseDistrict(user, "Kiaracondong")
		await next(user)
		await heading(1)
		await user.click(screen.getByRole("radio", { name: "Minuman kekinian" }))
		await next(user)
		await heading(2)
		await user.click(screen.getByRole("checkbox", { name: "Mahasiswa" }))
		await user.click(screen.getByRole("checkbox", { name: "Keluarga" }))
		await user.click(screen.getByRole("radio", { name: /^Premium/ }))
		await next(user, "Lihat hasil")
		await heading(3)
		expect(
			screen.getByText(
				"Kiaracondong mendapat skor 70 untuk kedai kopi (potensial, peringkat 1 dari 30).",
			),
		).toBeVisible()
		await next(user, "Mulai pakai PANDU")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: 10_000,
		})
		expect(saved.bodies[0]).toEqual({
			name: "Kopi Senja",
			stage: "jalan",
			areaId: 15,
			fnbType: "minuman",
			customers: ["mahasiswa", "keluarga"],
			priceRange: "premium",
		})
	})

	it("uses the eatery profile for a branch of a warung makan", async () => {
		const saved = recordSave()
		const { user } = await openWelcome()
		await user.click(screen.getByRole("radio", { name: /mau buka cabang/ }))
		await chooseDistrict(user, "Coblong")
		await next(user)
		await heading(1)
		await user.click(screen.getByRole("radio", { name: "Warung makan" }))
		expect(
			screen.getByText(
				"Skor memakai profil warung makan: pesaing dihitung dari restoran dan warung makan dalam radius 1 km",
			),
		).toBeVisible()
		await next(user)
		await next(user, "Lihat hasil")
		await heading(3)
		expect(screen.getByText("Warung makan, 6 faktor")).toBeVisible()
		await next(user, "Mulai pakai PANDU")
		await waitFor(() => expect(saved.bodies).toHaveLength(1))
		expect(saved.bodies[0]).toMatchObject({ stage: "cabang", areaId: 1, fnbType: "makan" })
	})

	it("refuses to move on without a stage, then without a district, then without a type", async () => {
		const { user } = await openWelcome()
		await next(user)
		expect(await screen.findByText("Pilih tahap usahamu")).toBeVisible()
		expect(screen.getAllByRole("radio")[0]).toHaveFocus()
		await user.click(screen.getByRole("radio", { name: /^Sudah jalan Aku mau memantau/ }))
		await next(user)
		expect(
			await screen.findByText(
				"Kecamatan lokasi usahamu dipakai untuk menghitung pesaing di sekitarmu.",
			),
		).toBeVisible()
		expect(screen.getByText("Pilih kecamatan lokasi usahamu")).toBeVisible()
		expect(screen.getByRole("button", { name: /Kecamatan lokasi usahamu/ })).toHaveFocus()
		await chooseDistrict(user, "Cidadap")
		expect(screen.queryByText("Pilih kecamatan lokasi usahamu")).toBeNull()
		await next(user)
		await heading(1)
		await next(user)
		expect(await screen.findByText("Pilih jenis usahamu")).toBeVisible()
		expect(screen.getByText("Pilih satu jenis usaha")).toBeVisible()
		await user.click(screen.getByRole("radio", { name: "Camilan" }))
		expect(screen.queryByText("Pilih satu jenis usaha")).toBeNull()
	})
})
