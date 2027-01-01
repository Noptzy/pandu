import type { ProductionPageModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-production-page.ts"
import type { ReactElement } from "react"
import { DuplicateGate } from "./duplicate-gate.tsx"
import { ImportPreviewDialog } from "./import-preview-dialog.tsx"
import { SaleFormDialog } from "./sale-form-dialog.tsx"
import { SalesImport } from "./sales-import.tsx"
import { SalesTable } from "./sales-table.tsx"

type SalesTabProps = {
	page: Pick<ProductionPageModel, "sale" | "upload"> & { sample?: ProductionPageModel["sample"] }
}

export function SalesTab(props: SalesTabProps): ReactElement {
	const { sale, upload, sample } = props.page
	return (
		<div className="grid grid-cols-[minmax(0,1.9fr)_minmax(320px,1fr)] items-start gap-5 max-[1100px]:grid-cols-[minmax(0,1fr)]">
			<SalesTable onAdd={sale.open} />
			<div className="grid min-w-0 content-start gap-5">
				<DuplicateGate />
				<SalesImport upload={upload} sample={sample} />
			</div>
			{sale.isOpen && <SaleFormDialog onClose={sale.close} />}
			{upload.view && (
				<ImportPreviewDialog
					view={upload.view}
					isSaving={upload.isSaving}
					onSave={upload.save}
					onCancel={upload.cancel}
				/>
			)}
		</div>
	)
}
