import { type ErrorComponentProps, Link } from "@tanstack/react-router"
import { Button, buttonStyles, Card } from "@web/components/ui"
import type { ReactElement } from "react"
import { usePetaError } from "../_hooks/use-peta-error.ts"

export function PetaError(props: ErrorComponentProps): ReactElement {
	const view = usePetaError(props)

	return (
		<main className="grid min-h-dvh place-items-center bg-background p-4">
			<Card className="grid w-[min(440px,100%)] gap-4 p-6 shadow-md">
				<div className="grid gap-1">
					<h1 className="text-[20px] leading-7">{view.title}</h1>
					<p role="alert" className="text-[14px] text-text-muted">
						{view.message}
					</p>
					{view.supportCode && (
						<small className="text-[12px] text-text-faint [overflow-wrap:anywhere]">
							{view.supportCode}
						</small>
					)}
				</div>
				<div className="flex flex-wrap gap-2">
					<Button variant="primary" icon="refresh" onPress={view.retry}>
						Coba lagi
					</Button>
					<Link to="/" className={buttonStyles()}>
						Kembali ke beranda
					</Link>
				</div>
			</Card>
		</main>
	)
}
