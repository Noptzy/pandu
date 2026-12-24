import { cn } from "@web/libs/clsx"
import { type ReactElement, useId } from "react"
import {
	Slider as AriaSlider,
	Label,
	SliderFill,
	SliderOutput,
	SliderThumb,
	SliderTrack,
} from "react-aria-components"

export type SliderProps = {
	label: string
	value: number
	onChange: (value: number) => void
	minValue?: number
	maxValue?: number
	step?: number
	hint?: string
	className?: string
}

export function Slider(props: SliderProps): ReactElement {
	const hintId = useId()
	return (
		<AriaSlider
			value={props.value}
			onChange={props.onChange}
			minValue={props.minValue}
			maxValue={props.maxValue}
			step={props.step}
			className={cn("grid gap-0.5", props.className)}
		>
			<div className="flex justify-between gap-3 text-[14px]">
				<Label className="font-semibold">{props.label}</Label>
				<SliderOutput className="font-semibold" />
			</div>
			<SliderTrack className="relative mx-2.5 h-6 cursor-pointer pointer-coarse:h-11">
				<div className="absolute -inset-x-2.5 top-1/2 h-1.5 -translate-y-1/2 overflow-hidden rounded-[3px] bg-surface-3">
					<SliderFill className="bg-accent" />
				</div>
				<SliderThumb
					aria-describedby={props.hint ? hintId : undefined}
					className="top-1/2 size-5 cursor-grab rounded-full border-2 border-accent bg-surface shadow-[0_1px_3px_var(--shade-2)] outline-none [transition:scale_140ms_var(--ease-out)] data-[dragging]:scale-[1.12] data-[dragging]:cursor-grabbing data-[focus-visible]:outline-2 data-[focus-visible]:outline-solid data-[focus-visible]:outline-offset-2 data-[focus-visible]:outline-accent"
				/>
			</SliderTrack>
			{props.hint && (
				<p id={hintId} className="text-[13px] text-text-faint">
					{props.hint}
				</p>
			)}
		</AriaSlider>
	)
}
