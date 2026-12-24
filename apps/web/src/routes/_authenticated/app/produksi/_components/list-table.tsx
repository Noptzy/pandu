import { MenuThumb } from "@web/components/features/menu"
import { type IconName, Table, TableCell, TableColumnHeader } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ComponentProps, ReactElement, ReactNode } from "react"

const EDGES = "first:pl-5 last:pr-5 max-[860px]:px-2 max-[860px]:first:pl-5 max-[860px]:last:pr-5"

export function ListTable(props: { label: string; children: ReactNode }): ReactElement {
	return (
		<div className="relative overflow-x-auto">
			<Table aria-label={props.label}>{props.children}</Table>
		</div>
	)
}

export function HeadCell(props: ComponentProps<"th">): ReactElement {
	return (
		<TableColumnHeader
			{...props}
			className={cn(
				"h-9 border-b-0 px-4 py-0 text-[13px] whitespace-nowrap text-text-faint",
				EDGES,
				props.className,
			)}
		/>
	)
}

export function Cell(props: ComponentProps<"td">): ReactElement {
	return (
		<TableCell
			{...props}
			className={cn(
				"h-[60px] border-t border-b-0 px-4 py-0 whitespace-nowrap",
				EDGES,
				props.className,
			)}
		/>
	)
}

type ThumbProps = {
	icon: IconName
	name: string
	note?: string
	isWarning?: boolean
	isMuted?: boolean
}

export function Thumb(props: ThumbProps): ReactElement {
	return (
		<span className="inline-flex items-center gap-3.5 text-left align-middle max-[860px]:gap-2.5">
			<MenuThumb name={props.name} icon={props.icon} isMuted={props.isMuted} />
			<span className="min-w-0 max-[860px]:whitespace-normal">
				<b
					className="block max-w-64 truncate font-semibold max-[860px]:max-w-none max-[860px]:whitespace-normal max-[860px]:break-words"
					title={props.name}
				>
					{props.name}
				</b>
				{props.note && (
					<small
						className={cn(
							"block text-[13px] leading-[18px] text-text-faint",
							props.isWarning && "text-warn",
						)}
					>
						{props.note}
					</small>
				)}
			</span>
		</span>
	)
}
