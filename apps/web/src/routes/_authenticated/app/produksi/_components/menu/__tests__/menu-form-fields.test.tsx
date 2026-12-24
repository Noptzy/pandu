import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useAppForm } from "@web/components/ui/form"
import { menuFormValues } from "@web/routes/_authenticated/app/produksi/_schema/menu.ts"
import { describe, expect, it } from "vitest"
import { MenuFormFields } from "../menu-form-fields.tsx"

function Harness() {
	const form = useAppForm({ defaultValues: menuFormValues(null) })
	return (
		<form.AppForm>
			<MenuFormFields form={form} />
			<form.Subscribe selector={(state) => `${state.values.category} ${state.values.unit}`}>
				{(text) => <output>{text}</output>}
			</form.Subscribe>
		</form.AppForm>
	)
}

describe("MenuFormFields", () => {
	it("menampilkan semua isian dan menyimpan pilihan", async () => {
		render(<Harness />)
		for (const label of ["Nama menu", "Harga jual (Rp)", "Modal per porsi (Rp)", "Stok sekarang"]) {
			expect(screen.getByRole("textbox", { name: label })).toBeInTheDocument()
		}
		await userEvent.click(screen.getByRole("radio", { name: "Camilan" }))
		await userEvent.click(screen.getByRole("radio", { name: "Pcs" }))
		expect(screen.getByRole("status")).toHaveTextContent("camilan pcs")
	})
})
