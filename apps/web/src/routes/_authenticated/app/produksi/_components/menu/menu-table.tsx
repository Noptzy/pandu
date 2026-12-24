import { IconButton, TableBody, TableHead, TableRow } from "@web/components/ui"
import type { MenuItem } from "@web/routes/_authenticated/app/produksi/_apis/menu.ts"
import type { MenuRowView } from "@web/routes/_authenticated/app/produksi/_data/menu-view.ts"
import type { ReactElement } from "react"
import { Cell, HeadCell, ListTable, Thumb } from "../list-table.tsx"

type MenuTableProps = {
	rows: MenuRowView[]
	onEdit: (item: MenuItem) => void
}

export function MenuTable(props: MenuTableProps): ReactElement {
	return (
		<ListTable label="Daftar menu">
			<TableHead>
				<TableRow>
					<HeadCell>Menu</HeadCell>
					<HeadCell>Kategori</HeadCell>
					<HeadCell className="text-right">Harga jual</HeadCell>
					<HeadCell className="text-right" title="Modal per porsi">
						HPP
					</HeadCell>
					<HeadCell className="text-right">Margin</HeadCell>
					<HeadCell className="text-right">Stok</HeadCell>
					<HeadCell className="text-right">Masa simpan</HeadCell>
					<HeadCell className="text-right">Laku per hari</HeadCell>
					<HeadCell>
						<span className="sr-only">Aksi</span>
					</HeadCell>
				</TableRow>
			</TableHead>
			<TableBody>
				{props.rows.map((row) => (
					<TableRow key={row.item.id}>
						<Cell>
							<Thumb icon={row.icon} name={row.item.name} />
						</Cell>
						<Cell className="text-text-muted">{row.category}</Cell>
						<Cell className="text-right">{row.price}</Cell>
						<Cell className="text-right">{row.cost}</Cell>
						<Cell className="text-right">{row.margin}</Cell>
						<Cell className="text-right">{row.stock}</Cell>
						<Cell className="text-right">{row.shelfLife}</Cell>
						<Cell className="text-right">{row.dailySales}</Cell>
						<Cell>
							<div className="flex justify-end gap-1">
								<IconButton
									icon="edit"
									aria-label={`Ubah ${row.item.name}`}
									onPress={() => props.onEdit(row.item)}
								/>
							</div>
						</Cell>
					</TableRow>
				))}
			</TableBody>
		</ListTable>
	)
}
