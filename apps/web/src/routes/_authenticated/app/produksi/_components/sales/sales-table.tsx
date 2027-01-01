import {
	Button,
	Card,
	CardHeader,
	LoadingLines,
	StateBox,
	TableBody,
	TableHead,
	TableRow,
} from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import {
	DUPLICATE_NOTE,
	type SaleRowView,
} from "@web/routes/_authenticated/app/produksi/_data/sale-view.ts"
import { useSalesList } from "@web/routes/_authenticated/app/produksi/_hooks/use-sales-list.ts"
import type { ReactElement } from "react"
import { Cell, HeadCell, ListTable } from "../list-table.tsx"
import { LoadFailed } from "../load-failed.tsx"
import { Pager } from "../pager.tsx"

function Rows(props: { rows: SaleRowView[] }): ReactElement {
	return (
		<ListTable label="Daftar penjualan">
			<TableHead>
				<TableRow>
					<HeadCell>Tanggal</HeadCell>
					<HeadCell>Menu</HeadCell>
					<HeadCell className="text-right">Jumlah</HeadCell>
					<HeadCell className="text-right">Pendapatan</HeadCell>
					<HeadCell>Catatan</HeadCell>
				</TableRow>
			</TableHead>
			<TableBody>
				{props.rows.map((row) => (
					<TableRow key={row.id} className={cn(row.isDuplicate && "bg-accent-soft")}>
						<Cell className="h-[46px]">{row.date}</Cell>
						<Cell className="h-[46px]">
							<span className="block max-w-56 truncate" title={row.name}>
								{row.name}
							</span>
						</Cell>
						<Cell className="h-[46px] text-right">{row.quantity}</Cell>
						<Cell className="h-[46px] text-right">{row.revenue}</Cell>
						<Cell className="h-[46px] text-warn">{row.isDuplicate && DUPLICATE_NOTE}</Cell>
					</TableRow>
				))}
			</TableBody>
		</ListTable>
	)
}

export function SalesTable(props: { onAdd: () => void }): ReactElement {
	const list = useSalesList()
	return (
		<Card className="min-w-0 overflow-hidden">
			<CardHeader
				title="Penjualan tercatat"
				description={list.subtitle}
				actions={
					<Button size="sm" icon="plus" onPress={props.onAdd}>
						Tambah penjualan
					</Button>
				}
			/>
			{list.status === "loading" && <LoadingLines label="Memuat daftar penjualan" />}
			{list.status === "failed" && (
				<LoadFailed
					title="Daftar penjualan belum bisa dimuat"
					failure={list.failure}
					onRetry={list.retry}
					isRetrying={list.isRetrying}
				/>
			)}
			{list.status === "empty" && (
				<StateBox
					title="Belum ada penjualan"
					text="Impor file dari kasirmu atau catat satu per satu. Dari sini PANDU tahu menu mana yang paling laku."
				>
					<Button variant="primary" icon="plus" onPress={props.onAdd}>
						Catat penjualan pertama
					</Button>
				</StateBox>
			)}
			{list.status === "ready" && (
				<>
					<Rows rows={list.rows} />
					{list.pager && <Pager {...list.pager} />}
				</>
			)}
		</Card>
	)
}
