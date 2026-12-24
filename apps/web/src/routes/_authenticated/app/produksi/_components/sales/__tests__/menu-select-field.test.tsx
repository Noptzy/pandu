import { configure, render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useAppForm } from "@web/components/ui/form"
import { describe, expect, it, vi } from "vitest"
import { MenuSelectField } from "../menu-select-field.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

function Harness() {
	const form = useAppForm({ defaultValues: { menuItemId: "" } })
	return (
		<form.AppForm>
			<form.AppField name="menuItemId">
				{() => <MenuSelectField items={[{ id: "m-1", label: "Seblak" }]} />}
			</form.AppField>
			<form.Subscribe selector={(state) => state.values.menuItemId}>
				{(value) => <output>{value}</output>}
			</form.Subscribe>
		</form.AppForm>
	)
}

describe("MenuSelectField", () => {
	it("menyimpan menu yang dipilih", async () => {
		render(<Harness />)
		await userEvent.click(screen.getByRole("button", { name: /Pilih menu/ }))
		await userEvent.click(screen.getByRole("option", { name: "Seblak" }))
		expect(screen.getByRole("status")).toHaveTextContent("m-1")
	})
})
