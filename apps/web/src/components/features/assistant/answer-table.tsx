import { Table, TableCell, TableColumnHeader } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement, ReactNode } from "react"

type CellProps = {
	isEnd?: boolean
	className?: string
	children: ReactNode
}

export function AnswerTable(props: { children: ReactNode }): ReactElement {
	return (
		<div className="min-w-0 overflow-x-auto">
			<Table className="leading-5">{props.children}</Table>
		</div>
	)
}

export function AnswerHead(props: CellProps): ReactElement {
	return (
		<TableColumnHeader
			className={cn(
				"border-0 p-0 pr-3 pb-2 text-[12px] whitespace-nowrap text-text-faint max-[480px]:pr-2",
				props.isEnd && "pr-0 pl-3 text-right max-[480px]:pr-0 max-[480px]:pl-2",
			)}
		>
			{props.children}
		</TableColumnHeader>
	)
}

export function AnswerCell(props: CellProps): ReactElement {
	return (
		<TableCell
			className={cn(
				"border-t border-b-0 px-0 py-2.5 pr-3 whitespace-nowrap max-[480px]:pr-2",
				props.isEnd && "pr-0 pl-3 text-right max-[480px]:pr-0 max-[480px]:pl-2",
				props.className,
			)}
		>
			{props.children}
		</TableCell>
	)
}
