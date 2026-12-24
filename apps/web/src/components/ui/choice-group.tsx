import { cn } from "@web/libs/clsx"
import { cva } from "class-variance-authority"
import type { ReactElement } from "react"
import { Radio, RadioGroup } from "react-aria-components"

export type ChoiceItem = {
	value: string
	label: string
	description?: string
}

export type ChoiceVariant = "card" | "chip" | "tier"

export type ChoiceGroupProps = {
	name: string
	label: string
	labelledBy?: string
	describedBy?: string
	isInvalid?: boolean
	variant: ChoiceVariant
	items: readonly ChoiceItem[]
	value: string | null
	onChange: (value: string) => void
	className?: string
}

export const choiceItemStyles = cva(
	[
		"group cursor-pointer text-left outline-none data-[selected]:bg-accent-soft",
		"data-[focus-visible]:outline-2 data-[focus-visible]:outline-solid data-[focus-visible]:outline-accent",
	],
	{
		variants: {
			variant: {
				card: "grid grid-cols-[20px_minmax(0,1fr)] gap-x-3.5 border-border px-[18px] py-3.5 not-first:border-t data-[focus-visible]:rounded-[12px] data-[focus-visible]:-outline-offset-3 [transition:background-color_160ms_ease] hover:not-data-[selected]:bg-surface-2",
				chip: "flex h-12 items-center rounded-[12px] border border-border-strong bg-surface px-4 font-semibold [transition:border-color_160ms_ease,background-color_160ms_ease,scale_160ms_var(--ease-out)] hover:not-data-[selected]:border-accent-line active:scale-[.98] data-[focus-visible]:outline-offset-2 data-[invalid]:border-danger data-[selected]:border-accent data-[selected]:text-accent motion-reduce:active:scale-100",
				tier: "grid grid-cols-[20px_minmax(0,1fr)] gap-x-2.5 border-border px-3.5 py-3 not-first:border-l data-[focus-visible]:rounded-[12px] data-[focus-visible]:-outline-offset-3 [transition:background-color_160ms_ease] hover:not-data-[selected]:bg-surface-2 max-[640px]:not-first:border-t max-[640px]:not-first:border-l-0",
			},
		},
	},
)

const JOINED =
	"grid overflow-hidden rounded-[14px] border border-border-strong bg-surface data-[invalid]:border-danger"

const groupStyles = cva("", {
	variants: {
		variant: {
			card: JOINED,
			chip: "grid grid-cols-2 gap-2",
			tier: `${JOINED} grid-cols-3 max-[640px]:grid-cols-1`,
		},
	},
})

export function ChoiceLeaf(): ReactElement {
	return (
		<span
			aria-hidden="true"
			className="ml-auto size-2.5 flex-none scale-[.8] rounded-leaf bg-accent opacity-0 [transition:opacity_140ms_ease,scale_160ms_var(--ease-out)] group-data-[selected]:scale-100 group-data-[selected]:opacity-100"
		/>
	)
}

const descriptionStyles = cva("col-start-2 text-text-muted", {
	variants: {
		variant: { card: "text-[14px] leading-5", chip: "", tier: "text-[13px] leading-[18px]" },
	},
})

function RadioBody(props: { item: ChoiceItem; variant: ChoiceVariant }): ReactElement {
	return (
		<>
			<span
				aria-hidden="true"
				className="row-span-2 mt-[3px] size-[18px] rounded-full border-[1.5px] border-border-strong bg-surface [transition:border-width_140ms_var(--ease-out),border-color_140ms_ease] group-data-[selected]:border-[6px] group-data-[selected]:border-accent"
			/>
			<b className="text-[15px] leading-6 font-semibold">{props.item.label}</b>
			{props.item.description && (
				<>
					{" "}
					<span className={descriptionStyles({ variant: props.variant })}>
						{props.item.description}
					</span>
				</>
			)}
		</>
	)
}

function ChipBody(props: { item: ChoiceItem }): ReactElement {
	return (
		<>
			{props.item.label}
			<ChoiceLeaf />
		</>
	)
}

export function ChoiceGroup(props: ChoiceGroupProps): ReactElement {
	return (
		<RadioGroup
			name={props.name}
			aria-label={props.label}
			aria-labelledby={props.labelledBy}
			aria-describedby={props.describedBy}
			isInvalid={props.isInvalid}
			value={props.value}
			onChange={props.onChange}
			className={cn(groupStyles({ variant: props.variant }), props.className)}
		>
			{props.items.map((item) => (
				<Radio
					key={item.value}
					value={item.value}
					className={choiceItemStyles({ variant: props.variant })}
				>
					{props.variant === "chip" && <ChipBody item={item} />}
					{props.variant !== "chip" && <RadioBody item={item} variant={props.variant} />}
				</Radio>
			))}
		</RadioGroup>
	)
}
