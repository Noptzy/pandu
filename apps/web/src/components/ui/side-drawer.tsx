import type { ReactElement, ReactNode } from "react"
import { Dialog as AriaDialog, Modal, ModalOverlay } from "react-aria-components"

type SideDrawerProps = {
	label: string
	isOpen: boolean
	onOpenChange: (isOpen: boolean) => void
	children: ReactNode
}

export function SideDrawer(props: SideDrawerProps): ReactElement {
	return (
		<ModalOverlay
			isOpen={props.isOpen}
			onOpenChange={props.onOpenChange}
			isDismissable
			className="fixed inset-0 z-50 [transition:opacity_320ms_var(--ease-drawer)]"
		>
			<Modal className="h-full w-[min(320px,86vw)] bg-surface shadow-[0_0_48px_var(--shade-2)] [transition:translate_320ms_var(--ease-drawer)] data-[exiting]:-translate-x-[105%] starting:-translate-x-[105%]">
				<AriaDialog
					aria-label={props.label}
					className="flex h-full flex-col gap-5 overflow-y-auto px-3 py-5 outline-none"
				>
					{props.children}
				</AriaDialog>
			</Modal>
		</ModalOverlay>
	)
}
