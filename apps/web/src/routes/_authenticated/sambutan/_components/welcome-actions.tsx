import { Button, Spinner } from "@web/components/ui"
import type { ReactElement } from "react"
import { WELCOME_ACTIONS } from "../_constants/welcome-copy.ts"
import { useWelcomeActions } from "../_hooks/use-welcome-actions.ts"

export function WelcomeActions(): ReactElement {
	const view = useWelcomeActions()
	return (
		<div className="mt-8 flex justify-end gap-2">
			{view.canGoBack && (
				<Button
					variant="ghost"
					size="lg"
					isDisabled={view.isSubmitting}
					onPress={view.back}
					className="mr-auto"
				>
					{WELCOME_ACTIONS.back}
				</Button>
			)}
			<Button
				type="submit"
				variant="primary"
				size="lg"
				isPending={view.isSubmitting}
				className="min-w-[150px] max-[640px]:flex-1"
			>
				{view.nextLabel}
				{view.isSubmitting && <Spinner />}
			</Button>
		</div>
	)
}
