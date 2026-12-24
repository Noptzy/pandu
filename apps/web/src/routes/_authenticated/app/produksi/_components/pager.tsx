import { IconButton, PlainButton } from "@web/components/ui"
import { cn } from "@web/libs/clsx"
import type { ReactElement } from "react"
import type { PagerItem } from "../_data/page-numbers.ts"

export type PagerProps = {
	summary: string
	items: PagerItem[]
	hasPrevious: boolean
	hasNext: boolean
	onPrevious: () => void
	onNext: () => void
	onPage: (page: number) => void
}

export function Pager(props: PagerProps): ReactElement {
	return (
		<div className="flex flex-wrap items-center justify-between gap-3 border-t border-border px-5 py-3 text-[13px] text-text-faint">
			<span>{props.summary}</span>
			<nav aria-label="Halaman" className="flex items-center gap-1">
				<IconButton
					icon="left"
					aria-label="Halaman sebelumnya"
					isDisabled={!props.hasPrevious}
					onPress={props.onPrevious}
					className="size-8"
				/>
				{props.items.map((item) => (
					<span key={item.key}>
						{item.page === null && <span className="px-1">…</span>}
						{item.page !== null && (
							<PlainButton
								aria-label={`Halaman ${item.page}`}
								aria-current={(item.isCurrent && "page") || undefined}
								onPress={() => props.onPage(item.page)}
								className={cn(
									"grid h-8 min-w-8 place-items-center rounded-sm px-2 text-center font-semibold text-text-muted hover:bg-surface-2",
									item.isCurrent && "bg-accent-soft text-accent hover:bg-accent-soft",
								)}
							>
								{item.page}
							</PlainButton>
						)}
					</span>
				))}
				<IconButton
					icon="right"
					aria-label="Halaman berikutnya"
					isDisabled={!props.hasNext}
					onPress={props.onNext}
					className="size-8"
				/>
			</nav>
		</div>
	)
}
