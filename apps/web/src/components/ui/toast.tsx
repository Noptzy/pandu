import { cva } from "class-variance-authority"
import type { ReactElement, ReactNode } from "react"
import { Button } from "react-aria-components"
import { type ToastItem, type ToastKind, useToasts } from "./toast-store.ts"

export type ToastIcons = Record<ToastKind | "close", ReactNode>

type ToastViewportProps = {
	icons: ToastIcons
}

type ToastCardProps = {
	item: ToastItem
	icons: ToastIcons
	onDismiss: (id: string) => void
}

const roleByKind = {
	success: "status",
	info: "status",
	danger: "alert",
} as const satisfies Record<ToastKind, "status" | "alert">

const toastCard = cva(
	[
		"grid grid-cols-[18px_1fr_28px] items-start gap-x-3 gap-y-0.5 rounded-[12px] border border-border bg-surface py-3 pr-2.5 pl-4 text-[14px] text-text shadow-[0_12px_32px_var(--shade-2)]",
		"[transition:opacity_400ms_ease,translate_400ms_ease] starting:translate-y-full starting:opacity-0",
	],
	{
		variants: {
			closing: { true: "translate-y-6 opacity-0 duration-200", false: "" },
		},
		defaultVariants: { closing: false },
	},
)

const toastIcon = cva("col-start-1 row-start-1 mt-[3px] flex", {
	variants: {
		kind: {
			success: "text-success",
			info: "text-accent",
			danger: "text-danger",
		},
	},
})

function ToastCard(props: ToastCardProps): ReactElement {
	return (
		<div role={roleByKind[props.item.kind]} className={toastCard({ closing: props.item.closing })}>
			<span className={toastIcon({ kind: props.item.kind })}>{props.icons[props.item.kind]}</span>
			<p className="col-start-2 row-start-1 leading-6 font-semibold">{props.item.title}</p>
			{props.item.text && (
				<p className="col-start-2 row-start-2 text-[13px] text-text-muted">{props.item.text}</p>
			)}
			<Button
				aria-label="Tutup pemberitahuan"
				onPress={() => props.onDismiss(props.item.id)}
				className="relative col-start-3 row-start-1 -mt-0.5 grid size-7 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-text-muted [transition:background-color_160ms_ease,color_160ms_ease] hover:bg-surface-2 hover:text-text pointer-coarse:before:absolute pointer-coarse:before:-inset-2"
			>
				{props.icons.close}
			</Button>
		</div>
	)
}

export function ToastViewport(props: ToastViewportProps): ReactElement {
	const toasts = useToasts()

	return (
		<div
			data-react-aria-top-layer
			className="fixed right-5 bottom-5 z-[90] grid w-[min(360px,calc(100vw-40px))] gap-2"
		>
			{toasts.items.map((item) => (
				<ToastCard key={item.id} item={item} icons={props.icons} onDismiss={toasts.dismiss} />
			))}
		</div>
	)
}
