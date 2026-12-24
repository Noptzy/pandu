import { OrbFace } from "@web/components/features/orb"
import { Button, Icon, Textarea } from "@web/components/ui"
import type { ReactElement } from "react"
import { useAskBox } from "./use-ask-box.ts"

export function AskBox(): ReactElement {
	const view = useAskBox()
	return (
		<form
			aria-label="Tanya asisten PANDU"
			onSubmit={view.submit}
			className="flex items-center gap-3 rounded-[16px] border border-border-strong bg-surface py-2.5 pr-2.5 pl-3 shadow-[0_1px_2px_var(--shade)] [transition:border-color_160ms_ease,box-shadow_160ms_ease] focus-within:border-accent focus-within:shadow-[0_0_0_3px_var(--accent-soft)]"
		>
			<span aria-hidden="true">
				<OrbFace {...view.orbProps} />
			</span>
			<Textarea
				autoGrow
				label="Tulis pertanyaan untuk asisten"
				placeholder="Mau buka usaha apa, di mana?"
				value={view.draft}
				maxLength={view.maxLength}
				onChange={view.write}
				onFocus={view.focus}
				onBlur={view.blur}
				onKeyDown={view.pressKey}
				className="max-h-24 min-h-9 py-1.5 text-[15px] leading-6 pointer-coarse:text-[16px]"
			/>
			<Button
				type="submit"
				variant="primary"
				aria-label="Kirim"
				isDisabled={!view.canSend}
				className="size-9 flex-none p-0 active:scale-[.94] disabled:border-surface-3 disabled:bg-surface-3 disabled:text-text-faint disabled:opacity-100 pointer-coarse:before:-inset-1"
			>
				<Icon name="send" />
			</Button>
		</form>
	)
}
