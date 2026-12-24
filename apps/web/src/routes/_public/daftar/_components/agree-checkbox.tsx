import { Checkbox, TextLink } from "@web/components/ui"
import type { ReactElement } from "react"
import { AGREEMENT_LINK_TEXT } from "../_constants/register-copy.ts"
import { useAgreeField } from "../_hooks/use-agree-field.ts"

export function AgreeCheckbox(): ReactElement {
	const view = useAgreeField()
	return (
		<div className="grid gap-2">
			<Checkbox
				name={view.name}
				isSelected={view.checked}
				onChange={view.onChange}
				onBlur={view.onBlur}
				isInvalid={view.isInvalid}
				aria-describedby={view.describedBy}
				className="h-auto items-start rounded-[6px] px-0 leading-[21px] text-text-muted hover:bg-transparent pointer-coarse:h-auto pointer-coarse:min-h-11 [&>span:first-child]:mt-0.5"
			>
				<span>
					Aku setuju dengan{" "}
					<TextLink
						to="/"
						hash="data"
						target="_blank"
						rel="noreferrer"
						onPointerDown={view.keepUnchanged}
						onPointerUp={view.keepUnchanged}
						onMouseDown={view.keepUnchanged}
						onClick={view.keepUnchanged}
					>
						{AGREEMENT_LINK_TEXT}
					</TextLink>
				</span>
			</Checkbox>
			{view.error && (
				<p id={view.errorId} role="alert" className="text-[13px] text-danger">
					{view.error}
				</p>
			)}
		</div>
	)
}
