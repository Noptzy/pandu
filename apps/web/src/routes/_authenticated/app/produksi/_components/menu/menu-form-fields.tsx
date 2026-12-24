import { Segmented } from "@web/components/ui"
import { withForm } from "@web/components/ui/form"
import {
	asCategory,
	asUnit,
	CATEGORY_LABELS,
	MENU_CATEGORIES,
	MENU_UNITS,
	UNIT_LABELS,
} from "@web/routes/_authenticated/app/produksi/_constants/menu-options.ts"
import { menuFormValues } from "@web/routes/_authenticated/app/produksi/_schema/menu.ts"
import type { ReactElement, ReactNode } from "react"

const CATEGORY_ITEMS = MENU_CATEGORIES.map((id) => ({ id, label: CATEGORY_LABELS[id] }))
const UNIT_ITEMS = MENU_UNITS.map((id) => ({ id, label: UNIT_LABELS[id] }))
const SEGMENTS = "flex flex-wrap"

function Choice(props: { label: string; children: ReactNode }): ReactElement {
	return (
		<div className="grid gap-[7px]">
			<span aria-hidden="true" className="text-[14px] font-semibold">
				{props.label}
			</span>
			{props.children}
		</div>
	)
}

export const MenuFormFields = withForm({
	defaultValues: menuFormValues(null),
	render: ({ form }) => (
		<>
			<form.AppField name="name">
				{(field) => (
					<field.FieldInput label="Nama menu" placeholder="Es Kopi Pandan" autoComplete="off" />
				)}
			</form.AppField>
			<form.AppField name="category">
				{(field) => (
					<Choice label="Kategori">
						<Segmented
							label="Kategori"
							items={CATEGORY_ITEMS}
							value={field.state.value}
							onChange={(id) => field.handleChange(asCategory(id))}
							className={SEGMENTS}
						/>
					</Choice>
				)}
			</form.AppField>
			<div className="grid grid-cols-2 items-start gap-3.5 max-[860px]:grid-cols-1">
				<form.AppField name="price">
					{(field) => (
						<field.FieldInput label="Harga jual (Rp)" inputMode="numeric" placeholder="20000" />
					)}
				</form.AppField>
				<form.AppField name="cost">
					{(field) => (
						<field.FieldInput label="Modal per porsi (Rp)" inputMode="numeric" placeholder="8000" />
					)}
				</form.AppField>
				<form.AppField name="stock">
					{(field) => (
						<field.FieldInput label="Stok sekarang" inputMode="numeric" placeholder="0" />
					)}
				</form.AppField>
				<form.AppField name="shelfLifeDays">
					{(field) => <field.FieldInput label="Tahan berapa hari" inputMode="numeric" />}
				</form.AppField>
			</div>
			<form.AppField name="unit">
				{(field) => (
					<Choice label="Satuan">
						<Segmented
							label="Satuan"
							items={UNIT_ITEMS}
							value={field.state.value}
							onChange={(id) => field.handleChange(asUnit(id))}
							className={SEGMENTS}
						/>
					</Choice>
				)}
			</form.AppField>
		</>
	),
})
