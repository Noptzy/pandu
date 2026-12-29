import { Icon } from "@web/components/ui"
import type { ReactElement } from "react"

const HIGHLIGHTS = [
	{ icon: "map", title: "Bukan cuma kira-kira", text: "Tiap kecamatan dilihat dari enam hal." },
	{ icon: "chat", title: "Tanya saja", text: "Jawabannya sama dengan angka di peta." },
	{ icon: "pot", title: "Masak secukupnya", text: "Dihitung dari jualanmu sendiri." },
] as const

export function Highlights(): ReactElement {
	return (
		<ul className="m-0 grid list-none grid-cols-3 divide-x divide-border border-t border-border p-0 max-[1000px]:grid-cols-1 max-[1000px]:divide-x-0 max-[1000px]:divide-y">
			{HIGHLIGHTS.map((item) => (
				<li key={item.title} className="flex items-start gap-3.5 p-5">
					<span className="grid size-11 flex-none place-items-center rounded-full bg-(--lime) text-(--lime-ink)">
						<Icon name={item.icon} />
					</span>
					<span>
						<b className="block text-[16px] font-bold">{item.title}</b>
						<span className="text-text-muted">{item.text}</span>
					</span>
				</li>
			))}
		</ul>
	)
}
