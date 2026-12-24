import { Button, Select } from "@web/components/ui"
import type { ReactElement } from "react"
import { STAGE_COPY } from "../_constants/welcome-copy.ts"
import { useDistrictField } from "../_hooks/use-district-field.ts"

export function DistrictField(): ReactElement {
	const view = useDistrictField()
	return (
		<div className="mt-[18px] grid gap-2 [&_[data-trigger-for]]:h-[46px] [&_[data-trigger-for]]:text-[15px]">
			<Select
				label={STAGE_COPY.areaLabel}
				name="areaId"
				items={view.items}
				value={view.value}
				onChange={view.onChange}
				placeholder={view.placeholder}
				error={view.error}
				isDisabled={view.isDisabled}
			/>
			{view.isFailed && (
				<div className="flex items-center justify-between gap-3">
					<p role="alert" className="text-[13px] text-danger">
						{STAGE_COPY.areaFailed}
					</p>
					<Button size="sm" onPress={view.retry}>
						{STAGE_COPY.retry}
					</Button>
				</div>
			)}
		</div>
	)
}
