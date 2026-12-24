import { createFileRoute } from "@tanstack/react-router"
import {
	ChatSection,
	Closing,
	Hero,
	Kitchen,
	LandingFooter,
	LandingNav,
	leaveLanding,
	openExample,
	Questions,
} from "@web/components/features/landing"
import type { ReactElement } from "react"

export const Route = createFileRoute("/")({
	onEnter: (match) => {
		void openExample(match.context.queryClient)
	},
	onLeave: leaveLanding,
	component: LandingPage,
})

function LandingPage(): ReactElement {
	return (
		<div data-landing="" className="overflow-x-clip">
			<LandingNav />
			<main>
				<Hero />
				<ChatSection />
				<Kitchen />
				<Questions />
				<Closing />
			</main>
			<LandingFooter />
		</div>
	)
}
