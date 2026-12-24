import { Button } from "@web/components/ui"
import type { MenuItem } from "@web/routes/_authenticated/app/produksi/_apis/menu.ts"
import { useSaleForm } from "@web/routes/_authenticated/app/produksi/_hooks/use-sale-form.ts"
import type { ReactElement } from "react"
import { DialogActions } from "../dialog-actions.tsx"
import { MenuSelectField } from "./menu-select-field.tsx"

export function SaleForm(props: { menu: MenuItem[]; onClose: () => void }): ReactElement {
	const view = useSaleForm(props.menu, props.onClose)
	return (
		<view.form.AppForm>
			<view.form.FormRoot className="grid gap-4">
				<view.form.AppField name="date">
					{(field) => <field.FieldInput label="Tanggal terjual" type="date" />}
				</view.form.AppField>
				<view.form.AppField
					name="menuItemId"
					listeners={{ onChange: ({ value }) => view.changeMenu(value) }}
				>
					{() => <MenuSelectField items={view.options} />}
				</view.form.AppField>
				<view.form.AppField
					name="quantity"
					listeners={{ onChange: ({ value }) => view.changeQuantity(value) }}
				>
					{(field) => (
						<field.FieldInput label="Jumlah terjual" inputMode="numeric" placeholder="12" />
					)}
				</view.form.AppField>
				<view.form.AppField
					name="revenue"
					listeners={{ onChange: ({ value }) => view.typeRevenue(value) }}
				>
					{(field) => (
						<field.FieldInput
							label="Total pendapatan (Rp)"
							hint="Terisi otomatis dari harga menu, boleh diubah"
							inputMode="numeric"
							placeholder="240000"
						/>
					)}
				</view.form.AppField>
				<view.form.FormError />
				<DialogActions>
					<Button onPress={props.onClose}>Batal</Button>
					<view.form.SubmitButton>Simpan penjualan</view.form.SubmitButton>
				</DialogActions>
			</view.form.FormRoot>
		</view.form.AppForm>
	)
}
