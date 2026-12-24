import { Card, CardBody, CardHeader, FilePicker, Icon, Spinner } from "@web/components/ui"
import { IMPORT_EXTENSIONS } from "@web/routes/_authenticated/app/produksi/_data/import-file.ts"
import type { SalesImportModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-sales-import.ts"
import type { ReactElement } from "react"

export function SalesImport(props: { upload: SalesImportModel }): ReactElement {
	const { upload } = props
	return (
		<Card>
			<CardHeader
				title="Impor file baru"
				description="Kolom yang dibaca: tanggal, menu, jumlah, pendapatan"
			/>
			<CardBody className="grid gap-2">
				<FilePicker
					accept={IMPORT_EXTENSIONS}
					onPick={upload.pick}
					isPending={upload.isChecking}
					className="h-auto w-full flex-col gap-1 rounded-[12px] border-[1.5px] border-dashed bg-transparent px-4 py-[26px] font-normal whitespace-normal text-text-muted hover:border-accent hover:bg-accent-soft"
				>
					{upload.isChecking && <Spinner className="mb-1 size-5 text-accent" />}
					{!upload.isChecking && <Icon name="upload" size={20} className="mb-1 text-accent" />}
					<b className="font-semibold text-text">{upload.pickLabel}</b>
					<small className="text-[13px]">Maksimal 2 MB. Diperiksa dulu sebelum disimpan.</small>
				</FilePicker>
				{upload.problem && (
					<p
						role="alert"
						className="rounded-md bg-danger-soft px-3.5 py-3 text-[14px] text-danger [overflow-wrap:anywhere]"
					>
						{upload.problem}
					</p>
				)}
			</CardBody>
		</Card>
	)
}
