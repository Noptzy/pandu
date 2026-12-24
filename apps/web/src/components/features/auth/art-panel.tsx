import { LetterMark } from "@web/components/ui"
import type { ReactElement, ReactNode } from "react"
import { ART_CREDIT } from "./art-copy.ts"

export type ArtArea = {
	readonly id: number
	readonly name: string
	readonly score: number
}

type ArtPanelProps = {
	label: string
	title: string
	text: string
	top: readonly ArtArea[]
	children: ReactNode
}

const PANEL = [
	"plum my-3 mr-3 grid grid-rows-[auto_minmax(0,1fr)_auto_auto] gap-7 rounded-[4px_72px_4px_72px] bg-background px-12 pt-11 pb-6 text-text",
	"max-[1024px]:order-2 max-[1024px]:mx-2 max-[1024px]:my-0 max-[1024px]:grid-cols-[minmax(0,1fr)_150px] max-[1024px]:grid-rows-none max-[1024px]:items-center max-[1024px]:gap-3 max-[1024px]:rounded-[4px_36px_4px_36px] max-[1024px]:px-5 max-[1024px]:py-[18px]",
]

export function ArtPanel(props: ArtPanelProps): ReactElement {
	return (
		<aside aria-label={props.label} className={PANEL.join(" ")}>
			<div>
				<h2 className="max-w-[18ch] text-[36px] leading-[42px] tracking-[-.028em] max-[1024px]:text-[20px] max-[1024px]:leading-[26px]">
					{props.title}
				</h2>
				<p className="mt-2.5 max-w-[46ch] text-[16px] leading-[25px] text-text-muted max-[1024px]:hidden">
					{props.text}
				</p>
			</div>
			<div className="grid min-h-0 place-items-center [&_svg]:h-full [&_svg]:max-h-[52vh] max-[1024px]:[&_svg]:max-h-[110px]">
				{props.children}
			</div>
			<ol className="m-0 grid min-h-[46px] list-none grid-cols-3 gap-6 p-0 max-[1024px]:hidden">
				{props.top.map((area, index) => (
					<li
						key={area.id}
						className="flex items-center gap-2.5 border-t border-border-strong pt-3.5"
					>
						<LetterMark letter={String(index + 1)} tone="soft" />
						<span className="min-w-0 flex-1">{area.name}</span>
						<b className="text-[20px] font-bold">{area.score}</b>
					</li>
				))}
			</ol>
			<p className="text-[12px] text-text-faint max-[1024px]:hidden">{ART_CREDIT}</p>
		</aside>
	)
}
