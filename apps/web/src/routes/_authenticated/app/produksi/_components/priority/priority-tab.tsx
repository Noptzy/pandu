import { Button, Card, CardHeader, LoadingLines, StateBox } from "@web/components/ui"
import { usePriority } from "@web/routes/_authenticated/app/produksi/_hooks/use-priority.ts"
import type { ReactElement } from "react"
import { LoadFailed } from "../load-failed.tsx"
import { PriorityTable } from "./priority-table.tsx"

export function PriorityTab(): ReactElement {
	const view = usePriority()
	return (
		<Card className="overflow-hidden">
			{view.isLoading && <LoadingLines label="Memuat prioritas produksi…" />}
			{view.failure && (
				<LoadFailed
					title="Prioritas produksi belum bisa dimuat"
					failure={view.failure}
					onRetry={view.retry}
					isRetrying={view.isRetrying}
				/>
			)}
			{view.isEmpty && (
				<StateBox
					title="Belum ada menu"
					text="Tambahkan menu yang kamu jual, lalu catat penjualannya. Setelah itu urutan produksi besok muncul di sini."
				>
					<Button variant="primary" onPress={view.openMenu}>
						Buka daftar menu
					</Button>
				</StateBox>
			)}
			{view.hasTable && (
				<>
					<CardHeader
						title={view.title}
						description={view.description}
						actions={
							<Button size="sm" icon="sliders" onPress={view.openWeights}>
								Ubah bobot
							</Button>
						}
					/>
					{view.hasNoSales && (
						<div className="flex flex-wrap items-center justify-between gap-3 border-t border-border bg-warn-soft px-5 py-3 text-[14px]">
							<p>Belum ada penjualan yang tercatat, jadi semua skor masih 0.</p>
							<Button size="sm" onPress={view.openSales}>
								Catat penjualan
							</Button>
						</div>
					)}
					{view.summary && (
						<div className="flex flex-wrap items-center justify-between gap-2 border-t border-border bg-surface-2 px-5 py-2.5 text-[13px] text-text-muted">
							<span>{view.summary}</span>
						</div>
					)}
					<PriorityTable rows={view.rows} onToggle={view.toggle} onRowClick={view.toggleFromRow} />
				</>
			)}
		</Card>
	)
}
