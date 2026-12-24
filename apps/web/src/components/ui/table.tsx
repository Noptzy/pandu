import { cn } from "@web/libs/clsx"
import type { ComponentProps, ReactElement } from "react"

type TableProps = ComponentProps<"table">

export function Table({ className, ...rest }: TableProps): ReactElement {
	return <table {...rest} className={cn("w-full border-collapse text-[14px]", className)} />
}

export function TableHead(props: ComponentProps<"thead">): ReactElement {
	return <thead {...props} />
}

export function TableBody(props: ComponentProps<"tbody">): ReactElement {
	return <tbody {...props} />
}

export function TableRow(props: ComponentProps<"tr">): ReactElement {
	return <tr {...props} />
}

type HighlightProps = {
	highlighted?: boolean
}

const CELL = "border-b border-border px-3 py-2.5 text-left align-middle"

export function TableColumnHeader({
	highlighted = false,
	className,
	...rest
}: ComponentProps<"th"> & HighlightProps): ReactElement {
	return (
		<th
			scope="col"
			data-highlighted={highlighted ? "true" : undefined}
			{...rest}
			className={cn(CELL, "font-semibold", highlighted && "bg-accent-soft", className)}
		/>
	)
}

export function TableRowHeader({ className, ...rest }: ComponentProps<"th">): ReactElement {
	return <th scope="row" {...rest} className={cn(CELL, "font-normal text-text-muted", className)} />
}

export function TableCell({
	highlighted = false,
	className,
	...rest
}: ComponentProps<"td"> & HighlightProps): ReactElement {
	return (
		<td
			data-highlighted={highlighted ? "true" : undefined}
			{...rest}
			className={cn(CELL, highlighted && "bg-accent-soft", className)}
		/>
	)
}
