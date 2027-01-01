import { Button, IconButton, TableBody, TableHead, TableRow } from "@web/components/ui"
import type { MenuItem } from "@web/routes/_authenticated/app/produksi/_apis/menu.ts"
import type { MenuRowView } from "@web/routes/_authenticated/app/produksi/_data/menu-view.ts"
import { type ReactElement, useEffect, useState } from "react"
import { Cell, HeadCell, ListTable, Thumb } from "../list-table.tsx"

type MenuTableProps = {
	rows: MenuRowView[]
	onEdit: (item: MenuItem) => void
	onAdjustStock?: (item: MenuItem, delta: number) => void
	adjustingId?: string | null
}

const COMPACT_QUERY = "(max-width: 860px)"

function useCompactLayout(): boolean {
	const [isCompact, setIsCompact] = useState(() =>
		typeof window !== "undefined" && typeof window.matchMedia === "function"
			? window.matchMedia(COMPACT_QUERY).matches
			: false,
	)

	useEffect(() => {
		if (typeof window === "undefined" || typeof window.matchMedia !== "function") return
		const media = window.matchMedia(COMPACT_QUERY)
		const update = () => setIsCompact(media.matches)
		update()
		media.addEventListener("change", update)
		return () => media.removeEventListener("change", update)
	}, [])

	return isCompact
}

function StockControl(props: {
	row: MenuRowView
	onAdjustStock?: (item: MenuItem, delta: number) => void
	adjustingId?: string | null
}): ReactElement {
	const { row, onAdjustStock, adjustingId } = props
	if (!onAdjustStock) return <span>{row.stock}</span>
	return (
		<div className="inline-flex items-center justify-end gap-1">
			<Button
				size="sm"
				variant="ghost"
				aria-label={`Kurangi stok ${row.item.name}`}
				isDisabled={row.item.stock <= 0 || adjustingId === row.item.id}
				onPress={() => onAdjustStock(row.item, -1)}
				className="h-7 min-w-7 px-0"
			>
				-
			</Button>
			<span className="min-w-8 text-center tabular-nums">{row.stock}</span>
			<Button
				size="sm"
				variant="ghost"
				aria-label={`Tambah stok ${row.item.name}`}
				isDisabled={adjustingId === row.item.id}
				onPress={() => onAdjustStock(row.item, 1)}
				className="h-7 min-w-7 px-0"
			>
				+
			</Button>
		</div>
	)
}

function CompactMenuCards(props: MenuTableProps): ReactElement {
	return (
		<section aria-label="Daftar menu" className="grid divide-y divide-border">
			{props.rows.map((row) => (
				<article key={row.item.id} className="grid gap-3 px-4 py-3.5">
					<div className="flex items-start justify-between gap-3">
						<Thumb icon={row.icon} name={row.item.name} note={row.category} />
						<IconButton
							icon="edit"
							aria-label={`Ubah ${row.item.name}`}
							onPress={() => props.onEdit(row.item)}
						/>
					</div>
					<dl className="grid grid-cols-2 gap-x-4 gap-y-2 text-[13px]">
						<div className="flex items-baseline justify-between gap-2">
							<dt className="text-text-faint">Harga</dt>
							<dd className="font-medium tabular-nums">{row.price}</dd>
						</div>
						<div className="flex items-baseline justify-between gap-2">
							<dt className="text-text-faint">HPP</dt>
							<dd className="tabular-nums">{row.cost}</dd>
						</div>
						<div className="flex items-baseline justify-between gap-2">
							<dt className="text-text-faint">Margin</dt>
							<dd className="tabular-nums">{row.margin}</dd>
						</div>
						<div className="flex items-baseline justify-between gap-2">
							<dt className="text-text-faint">Laku/hari</dt>
							<dd className="tabular-nums">{row.dailySales}</dd>
						</div>
					</dl>
					<div className="flex items-center justify-between gap-2 border-t border-border/60 pt-2.5 text-[13px]">
						<span className="text-text-faint">Stok · {row.shelfLife}</span>
						<StockControl
							row={row}
							onAdjustStock={props.onAdjustStock}
							adjustingId={props.adjustingId}
						/>
					</div>
				</article>
			))}
		</section>
	)
}

export function MenuTable(props: MenuTableProps): ReactElement {
	const isCompact = useCompactLayout()
	if (isCompact) return <CompactMenuCards {...props} />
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
						<Cell className="text-right">
							<StockControl
								row={row}
								onAdjustStock={props.onAdjustStock}
								adjustingId={props.adjustingId}
							/>
						</Cell>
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
