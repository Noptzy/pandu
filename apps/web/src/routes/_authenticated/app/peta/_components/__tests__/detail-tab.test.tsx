import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { DetailTab } from "../detail-tab.tsx"

const compare = { label: "Bandingkan", icon: "cols", pressed: false, toggle: vi.fn() }
const save = {
	label: "Simpan ke incaran",
	icon: "bookmark",
	disabled: false,
	pending: false,
	press: vi.fn(),
}
const base = {
	isDeciding: false,
	isEmpty: false,
	missing: null,
	header: {
		title: "Coblong",
		subtitle: "Kedai kopi · peringkat 12 dari 30",
		score: "54",
		unit: "dari 100",
		verdict: "Perlu cek lapangan",
		ramp: 2,
	},
	isLoading: false,
	problem: null,
	body: { sentence: "223 kafe.", factors: [], reasons: [{ id: "r-0", text: "Ramai." }], risks: [] },
	compare,
	save,
}

const state = vi.hoisted(() => ({ view: {} as object }))

vi.mock("@web/routes/_authenticated/app/peta/_hooks/use-detail-tab.ts", () => ({
	useDetailTab: () => state.view,
}))

beforeEach(() => {
	vi.clearAllMocks()
})

describe("DetailTab", () => {
	it("menampilkan rincian dan menyambungkan kedua tombol", async () => {
		state.view = base
		render(<DetailTab />)
		expect(screen.getByRole("heading", { name: "Coblong" })).toBeInTheDocument()
		expect(screen.getByText("Ramai.")).toBeInTheDocument()
		expect(screen.queryByText("Cek dulu di lapangan")).toBeNull()
		await userEvent.click(screen.getByRole("button", { name: "Bandingkan" }))
		await userEvent.click(screen.getByRole("button", { name: "Simpan ke incaran" }))
		expect(compare.toggle).toHaveBeenCalled()
		expect(save.press).toHaveBeenCalled()
	})

	it("mematikan tombol simpan saat sudah tersimpan", () => {
		state.view = { ...base, save: { ...save, disabled: true, label: "Sudah di incaran" } }
		render(<DetailTab />)
		expect(screen.getByRole("button", { name: "Sudah di incaran" })).toBeDisabled()
	})

	it("mengajak memilih kecamatan tanpa tombol aksi", () => {
		state.view = { ...base, isEmpty: true, header: null, body: null }
		render(<DetailTab />)
		expect(screen.getByRole("heading", { name: "Pilih kecamatan di peta" })).toBeInTheDocument()
		expect(screen.queryByRole("button")).toBeNull()
	})
})
