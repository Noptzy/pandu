import { CATEGORY_LABELS, UNIT_LABELS } from "../_constants/menu-options.ts"
import type { MenuFormValues } from "../_schema/menu.ts"
import { parseWhole } from "../_schema/whole-number.ts"
import { formatCount, formatRupiah, marginPercent } from "./format.ts"

export function menuReviewRows(values: MenuFormValues) {
	const price = parseWhole(values.price) ?? 0
	const cost = parseWhole(values.cost) ?? 0
	const unit = UNIT_LABELS[values.unit].toLowerCase()
	return [
		{ label: "Nama menu", value: values.name.trim() },
		{ label: "Kategori", value: CATEGORY_LABELS[values.category] },
		{ label: "Harga jual", value: formatRupiah(price) },
		{ label: "Modal per porsi", value: formatRupiah(cost) },
		{ label: "Margin", value: `${marginPercent(price, cost)}%` },
		{ label: "Stok", value: `${formatCount(parseWhole(values.stock) ?? 0)} ${unit}` },
		{ label: "Tahan", value: `${formatCount(parseWhole(values.shelfLifeDays) ?? 0)} hari` },
	]
}
