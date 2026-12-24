import { type ReactElement, type ReactNode, useId } from "react"
import { Dialog as AriaDialog, Button, Heading, Modal, ModalOverlay } from "react-aria-components"
import { iconButtonStyles } from "./icon-button.tsx"

type DialogProps = {
	title: string
	description?: string
	closeIcon: ReactNode
	footer?: ReactNode
	children: ReactNode
	isOpen?: boolean
	onOpenChange?: (isOpen: boolean) => void
}

export function Dialog(props: DialogProps): ReactElement {
	const descriptionId = useId()

	return (
		<ModalOverlay
			isOpen={props.isOpen}
			onOpenChange={props.onOpenChange}
			isDismissable
			className="fixed inset-0 z-[70] grid place-items-center bg-scrim p-4 [transition:opacity_200ms_ease] starting:opacity-0 data-[exiting]:opacity-0"
		>
			<Modal className="w-[min(500px,100%)] [transition:opacity_240ms_var(--ease-out),scale_240ms_var(--ease-out)] starting:scale-[.96] starting:opacity-0">
				<AriaDialog
					aria-describedby={(props.description && descriptionId) || undefined}
					className="max-h-[calc(100vh-32px)] overflow-auto rounded-xl bg-surface text-text shadow-[0_24px_64px_var(--shade-2)] outline-none"
				>
					<div className="flex items-start justify-between gap-3 pt-[22px] pr-5 pl-6">
						<div>
							<Heading slot="title" className="text-[19px] leading-[26px]">
								{props.title}
							</Heading>
							{props.description && (
								<p id={descriptionId} className="mt-1 text-[14px] text-text-muted">
									{props.description}
								</p>
							)}
						</div>
						<Button slot="close" aria-label="Tutup" className={iconButtonStyles()}>
							{props.closeIcon}
						</Button>
					</div>
					<div className="grid gap-4 px-6 pt-[18px] pb-[22px]">{props.children}</div>
					{props.footer && (
						<div className="flex justify-end gap-2 px-6 pb-[22px]">{props.footer}</div>
					)}
				</AriaDialog>
			</Modal>
		</ModalOverlay>
	)
}
