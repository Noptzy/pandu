import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import {
	Button,
	Disclosure,
	DisclosureGroup,
	DisclosurePanel,
	Heading,
} from "react-aria-components"
import { Icon } from "./icon.tsx"

export type AccordionItem = {
	readonly id: string
	readonly question: string
	readonly answer: string
}

const triggerStyles = cva(
	"group flex w-full cursor-pointer items-center justify-between gap-4 border-0 bg-transparent px-0 text-left font-semibold [transition:color_160ms_ease] hover:text-accent",
	{ variants: { size: { md: "py-4 text-[14px]", lg: "py-[18px] text-[16px]" } } },
)

const panelStyles = cva("m-0 pr-8 pb-[18px] text-text-muted", {
	variants: { size: { md: "text-[14px]", lg: "text-[15px] leading-6" } },
})

export type AccordionProps = {
	items: readonly AccordionItem[]
	headingLevel: 3 | 4
	size?: "md" | "lg"
	openId?: string
	className?: string
}

export function Accordion(props: AccordionProps): ReactElement {
	const size = props.size ?? "md"
	return (
		<DisclosureGroup
			allowsMultipleExpanded
			defaultExpandedKeys={props.openId ? [props.openId] : undefined}
			className={props.className}
		>
			{props.items.map((item) => (
				<Disclosure key={item.id} id={item.id} className="border-b border-border">
					<Heading level={props.headingLevel} className="m-0 tracking-normal">
						<Button slot="trigger" className={triggerStyles({ size })}>
							<span className="min-w-0">{item.question}</span>
							<Icon
								name="down"
								className="text-text-faint [transition:rotate_200ms_var(--ease-out)] group-aria-expanded:rotate-180"
							/>
						</Button>
					</Heading>
					<DisclosurePanel role="region">
						<p className={panelStyles({ size })}>{item.answer}</p>
					</DisclosurePanel>
				</Disclosure>
			))}
		</DisclosureGroup>
	)
}
