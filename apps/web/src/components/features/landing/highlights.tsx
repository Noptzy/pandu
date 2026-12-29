import { Icon } from "@web/components/ui"
import type { ReactElement } from "react"

const HIGHLIGHTS = [
	{ icon: "map", title: "Bukan cuma kira-kira", text: "Tiap kecamatan dilihat dari enam hal." },
	{ icon: "chat", title: "Tanya saja", text: "Jawabannya sama dengan angka di peta." },
	{ icon: "pot", title: "Masak secukupnya", text: "Dihitung dari jualanmu sendiri." },
] as const

export function Highlights(): ReactElement {
	return (
		<ul className="m-0 mt-14 grid list-none grid-cols-3 gap-6 p-0 text-left max-[640px]:mt-10 max-[640px]:grid-cols-1 max-[640px]:gap-4">
			{HIGHLIGHTS.map((item) => (
				<li key={item.title} className="flex items-start gap-3.5">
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
