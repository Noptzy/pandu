import { Button, Dialog, Icon, Spinner } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type {
	PreviewRowView,
	PreviewView,
} from "@web/routes/_authenticated/app/produksi/_data/import-view.ts"
import type { ReactElement } from "react"
import { DialogActions } from "../dialog-actions.tsx"

type ImportPreviewDialogProps = {
	view: PreviewView
	isSaving: boolean
	onSave: () => void
	onCancel: () => void
}

function Row(props: { row: PreviewRowView }): ReactElement {
	const { row } = props
	return (
		<li className={cn("grid gap-0.5 px-3 py-2 text-[13px]", row.isProblem && "bg-warn-soft")}>
			<span className="flex items-start justify-between gap-3">
				<b className="min-w-0 font-semibold [overflow-wrap:anywhere]">{row.title}</b>
				<span className={cn("flex-none font-semibold text-success", row.isProblem && "text-warn")}>
					{row.status}
				</span>
			</span>
			<span className="text-text-muted">{row.detail}</span>
			{row.reason && <span className="text-text [overflow-wrap:anywhere]">{row.reason}</span>}
		</li>
	)
}

export function ImportPreviewDialog(props: ImportPreviewDialogProps): ReactElement {
	const { view } = props
	return (
		<Dialog
			isOpen
			onOpenChange={(isOpen) => {
				if (!isOpen) props.onCancel()
			}}
			title="Periksa sebelum menyimpan"
			description={view.description}
			closeIcon={<Icon name="x" />}
		>
			<dl className="m-0 grid grid-cols-3 gap-2">
				{view.counts.map((count) => (
					<div key={count.label} className="grid gap-0.5 rounded-[12px] border border-border p-3">
						<dt className="text-[12px] text-text-muted">{count.label}</dt>
						<dd className="m-0 text-[20px] leading-6 font-semibold">{count.value}</dd>
					</div>
				))}
			</dl>
			<ul
				aria-label="Isi file"
				className="m-0 grid max-h-64 list-none overflow-auto rounded-[12px] border border-border p-0 [&>li+li]:border-t [&>li+li]:border-border"
			>
				{view.rows.map((row) => (
					<Row key={row.line} row={row} />
				))}
			</ul>
			{view.hiddenNote && <p className="text-[13px] text-text-faint">{view.hiddenNote}</p>}
			<DialogActions>
				<Button isDisabled={props.isSaving} onPress={props.onCancel}>
					Batal
				</Button>
				<Button
					variant="primary"
					isPending={props.isSaving}
					isDisabled={!view.canSave}
					onPress={props.onSave}
				>
					{view.saveLabel}
					{props.isSaving && <Spinner />}
				</Button>
			</DialogActions>
		</Dialog>
	)
}
