import { Button, Icon, Textarea } from "@web/components/ui"
import type { FormEvent, ReactElement } from "react"
import { ASSISTANT_COPY, MESSAGE_MAX_LENGTH } from "./assistant-copy.ts"
import type { ComposerState } from "./use-composer.ts"

type ComposerProps = {
	composer: ComposerState
	placeholder: string
	focusOnOpen?: boolean
}

export function Composer(props: ComposerProps): ReactElement {
	const composer = props.composer
	const submit = (event: FormEvent) => {
		event.preventDefault()
		composer.submit()
	}

	return (
		<form
			onSubmit={submit}
			className="flex items-end gap-2 rounded-[16px] border border-border-strong bg-surface pr-2 shadow-[0_1px_2px_var(--shade)] [transition:border-color_160ms_ease,box-shadow_160ms_ease] focus-within:border-accent focus-within:shadow-[0_0_0_3px_var(--accent-soft)]"
		>
			<Textarea
				autoGrow
				autoFocus={props.focusOnOpen}
				label={ASSISTANT_COPY.composerLabel}
				placeholder={props.placeholder}
				textAreaRef={composer.inputRef}
				value={composer.draft}
				onChange={composer.write}
				onKeyDown={composer.onKeyDown}
				onFocus={composer.onFocus}
				onBlur={composer.onBlur}
				maxLength={MESSAGE_MAX_LENGTH}
				className="max-h-[172px] min-h-[52px] py-3.5 pl-4 text-[15px] leading-6 max-[860px]:text-[16px] group-data-[narrow]/chat:text-[14px] pointer-coarse:text-[16px]"
			/>
			<Button
				type="submit"
				variant="primary"
				aria-label={composer.buttonLabel}
				isDisabled={!composer.canPress}
				className="mb-2 size-9 flex-none p-0 active:scale-[.94] disabled:border-surface-3 disabled:bg-surface-3 disabled:text-text-faint disabled:opacity-100 pointer-coarse:before:-inset-1"
			>
				{!composer.busy && <Icon name="send" />}
				{composer.busy && <span className="size-[11px] rounded-[2px] bg-current" />}
			</Button>
		</form>
	)
}
