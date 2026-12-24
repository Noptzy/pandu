import type { ReactElement, ReactNode } from "react"

type SettingsSectionProps = {
	title: string
	description: string
	children: ReactNode
}

export function SettingsSection(props: SettingsSectionProps): ReactElement {
	return (
		<section
			aria-label={props.title}
			className="grid grid-cols-[minmax(220px,1fr)_minmax(0,2.4fr)] gap-x-12 gap-y-6 border-b border-border py-7 max-[860px]:grid-cols-[minmax(0,1fr)]"
		>
			<div>
				<h3 className="text-[16px] leading-6">{props.title}</h3>
				<p className="mt-0.5 text-text-muted">{props.description}</p>
			</div>
			<div className="grid min-w-0 justify-items-start gap-[18px]">{props.children}</div>
		</section>
	)
}
