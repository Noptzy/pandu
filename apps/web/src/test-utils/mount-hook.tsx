import { QueryClient } from "@tanstack/react-query"
import { screen } from "@testing-library/react"
import { renderInRouter } from "./render-app.tsx"

type CaptureProps<T> = { useHook: () => T; sink: { current: T | null } }

function Capture<T>(props: CaptureProps<T>) {
	props.sink.current = props.useHook()
	return <p>terpasang</p>
}

export async function mountHook<T>(useHook: () => T, queryClient = new QueryClient(), url = "/") {
	const sink: { current: T | null } = { current: null }
	const router = renderInRouter(<Capture useHook={useHook} sink={sink} />, queryClient, url)
	await screen.findByText("terpasang")
	return {
		router,
		queryClient,
		value(): T {
			if (sink.current === null) throw new Error("hook belum terpasang")
			return sink.current
		},
	}
}
