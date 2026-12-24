import { Spinner } from "@web/components/ui"
import type { ReactElement } from "react"

export function PendingPage(): ReactElement {
	return (
		<main className="grid min-h-dvh place-items-center bg-background px-6 text-text-muted">
			<p role="status" className="flex items-center gap-3 text-[15px]">
				<Spinner />
				Sebentar, halamannya sedang disiapkan…
			</p>
		</main>
	)
}
