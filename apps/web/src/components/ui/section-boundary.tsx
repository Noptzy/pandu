import { QueryErrorResetBoundary } from "@tanstack/react-query"
import { CatchBoundary } from "@tanstack/react-router"
import { type ReactElement, type ReactNode, Suspense } from "react"
import { LinkButton } from "./link-button.tsx"

type SectionBoundaryProps = {
	name: string
	failedText: string
	pending: ReactNode
	children: ReactNode
}

const RETRY = "Coba lagi"

export function SectionBoundary(props: SectionBoundaryProps): ReactElement {
	return (
		<QueryErrorResetBoundary>
			{(query) => (
				<CatchBoundary
					getResetKey={() => props.name}
					onCatch={() => undefined}
					errorComponent={(failure) => (
						<div
							role="alert"
							className="flex flex-wrap items-center gap-x-3.5 gap-y-2 text-[14px] text-text-muted"
						>
							{props.failedText}
							<LinkButton
								onPress={() => {
									query.reset()
									failure.reset()
								}}
							>
								{RETRY}
							</LinkButton>
						</div>
					)}
				>
					<Suspense fallback={props.pending}>{props.children}</Suspense>
				</CatchBoundary>
			)}
		</QueryErrorResetBoundary>
	)
}
