import { Button, LoadingLines, StateBox } from "@web/components/ui"
import type { MenuItem } from "@web/routes/_authenticated/app/produksi/_apis/menu.ts"
import type { MenuDialogs } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-dialogs.ts"
import type { MenuList } from "@web/routes/_authenticated/app/produksi/_hooks/use-menu-list.ts"
import type { ReactElement } from "react"
import { LoadFailed } from "../load-failed.tsx"
import { Pager } from "../pager.tsx"
import { MenuTable } from "./menu-table.tsx"

type MenuContentProps = {
	list: MenuList
	dialogs: MenuDialogs
	onClear: () => void
	onAdjustStock?: (item: MenuItem, delta: number) => void
	adjustingId?: string | null
}

export function MenuContent(props: MenuContentProps): ReactElement {
	const { list, dialogs } = props
	if (list.status === "loading") return <LoadingLines label="Memuat daftar menu" />
	if (list.status === "failed") {
		return (
			<LoadFailed
				title="Daftar menu belum bisa dimuat"
				failure={list.failure}
				onRetry={list.retry}
				isRetrying={list.isRetrying}
			/>
		)
	}
	if (list.status === "empty" && list.isFiltered) {
		return (
			<StateBox title="Tidak ada menu yang cocok" text="Ubah kata kunci atau kategori.">
				<Button onPress={props.onClear}>Hapus filter</Button>
			</StateBox>
		)
	}
	if (list.status === "empty") {
		return (
			<StateBox
				title="Belum ada menu"
				text="Tambahkan menu pertamamu supaya prioritas produksi bisa dihitung."
			>
				<Button variant="primary" icon="plus" onPress={dialogs.add}>
					Tambah menu
				</Button>
			</StateBox>
		)
	}
	return (
		<>
			<MenuTable
				rows={list.rows}
				onEdit={dialogs.edit}
				onAdjustStock={props.onAdjustStock}
				adjustingId={props.adjustingId}
			/>
			{list.pager && <Pager {...list.pager} />}
		</>
	)
}
