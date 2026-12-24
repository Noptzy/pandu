import { Button, Dialog, Icon, LoadingLines } from "@web/components/ui"
import { useSaleMenu } from "@web/routes/_authenticated/app/produksi/_hooks/use-sale-menu.ts"
import type { ReactElement } from "react"
import { DialogActions } from "../dialog-actions.tsx"
import { LoadFailed } from "../load-failed.tsx"
import { SaleForm } from "./sale-form.tsx"

export function SaleFormDialog(props: { onClose: () => void }): ReactElement {
	const menu = useSaleMenu()
	return (
		<Dialog
			isOpen
			onOpenChange={(isOpen) => {
				if (!isOpen) props.onClose()
			}}
			title="Tambah penjualan"
			description="Catat penjualan yang belum ada di file kasirmu"
			closeIcon={<Icon name="x" />}
		>
			{menu.status === "loading" && <LoadingLines label="Memuat daftar menu" />}
			{menu.status === "failed" && (
				<LoadFailed
					title="Daftar menu belum bisa dimuat"
					failure={menu.failure}
					onRetry={menu.retry}
					isRetrying={menu.isRetrying}
				/>
			)}
			{menu.status === "empty" && (
				<>
					<p className="text-[14px] text-text-muted">
						Belum ada menu. Tambahkan menu dulu supaya penjualannya bisa dicatat.
					</p>
					<DialogActions>
						<Button onPress={props.onClose}>Batal</Button>
						<Button variant="primary" onPress={menu.openMenuTab}>
							Buka tab Menu
						</Button>
					</DialogActions>
				</>
			)}
			{menu.status === "ready" && <SaleForm menu={menu.items} onClose={props.onClose} />}
		</Dialog>
	)
}
