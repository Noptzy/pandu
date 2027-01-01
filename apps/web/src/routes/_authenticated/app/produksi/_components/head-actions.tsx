import { Button, FilePicker, Icon, Spinner } from "@web/components/ui"
import type { ReactElement } from "react"
import { IMPORT_EXTENSIONS } from "../_data/import-file.ts"
import type { ProductionPageModel } from "../_hooks/use-production-page.ts"

export function HeadActions(props: { page: ProductionPageModel }): ReactElement {
	const { tab, plan, menu, upload, sample } = props.page
	return (
		<>
			{tab === "prioritas" && (plan.isReady || plan.isUsed) && (
				<Button variant="primary" isDisabled={!plan.isReady} onPress={plan.open}>
					{plan.isUsed && <Icon name="check" />}
					{plan.isUsed && "Rencana dipakai"}
					{!plan.isUsed && "Pakai rencana"}
				</Button>
			)}
			{tab === "menu" && (
				<Button variant="primary" icon="plus" onPress={menu.add}>
					Tambah menu
				</Button>
			)}
			{tab === "penjualan" && (
				<>
					<Button icon="download" isPending={sample.isPreparing} onPress={sample.download}>
						Contoh CSV
					</Button>
					<FilePicker
						variant="primary"
						icon="upload"
						accept={IMPORT_EXTENSIONS}
						onPick={upload.pick}
						isPending={upload.isChecking}
					>
						Impor CSV
						{upload.isChecking && <Spinner />}
					</FilePicker>
				</>
			)}
		</>
	)
}
