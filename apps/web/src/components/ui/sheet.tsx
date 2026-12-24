import type { ReactElement, ReactNode } from "react"
import { Dialog as AriaDialog, Heading, Modal, ModalOverlay } from "react-aria-components"
import { IconButton } from "./icon-button.tsx"

type SheetProps = {
	title: string
	footer?: ReactNode
	children: ReactNode
	isOpen?: boolean
	onOpenChange?: (isOpen: boolean) => void
}

export function Sheet(props: SheetProps): ReactElement {
	return (
		<ModalOverlay
			isOpen={props.isOpen}
			onOpenChange={props.onOpenChange}
			isDismissable
			className="fixed inset-0 z-[70] flex justify-end bg-scrim-soft [transition:opacity_200ms_ease] starting:opacity-0 data-[exiting]:opacity-0"
		>
			<Modal className="h-full w-[min(540px,100%)] [transition:translate_320ms_var(--ease-drawer)] data-[exiting]:translate-x-full starting:translate-x-full">
				<AriaDialog className="flex h-full min-w-0 flex-col border-l border-border bg-surface text-text shadow-lg outline-none">
					<div className="flex flex-none items-center justify-between gap-3 border-b border-border py-4 pr-4 pl-6 max-[900px]:pl-4">
						<Heading
							slot="title"
							className="min-w-0 text-[18px] leading-6 [overflow-wrap:anywhere]"
						>
							{props.title}
						</Heading>
						<IconButton slot="close" icon="x" aria-label="Tutup" />
					</div>
					<div className="grid min-h-0 min-w-0 flex-1 content-start gap-6 overflow-x-hidden overflow-y-auto px-6 pt-5 pb-6 [overflow-wrap:anywhere] max-[900px]:px-4">
						{props.children}
					</div>
					{props.footer && (
						<div className="flex-none border-t border-border px-6 py-3 text-[12px] text-text-faint [overflow-wrap:anywhere] max-[900px]:px-4">
							{props.footer}
						</div>
					)}
				</AriaDialog>
			</Modal>
		</ModalOverlay>
	)
}
