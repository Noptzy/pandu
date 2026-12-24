import { type ErrorComponentProps, Link } from "@tanstack/react-router"
import { Button } from "@web/components/ui"
import { useRetry } from "../_hooks"

export function ErrorPage({ reset }: ErrorComponentProps) {
	const retry = useRetry(reset)

	return (
		<main>
			<h1>Ada yang salah di sistem kami</h1>
			<p>Coba lagi sebentar lagi. Kalau masih sama, kembali ke beranda dulu.</p>
			<Button onPress={retry}>Coba lagi</Button>
			<Link to="/">Kembali ke beranda</Link>
		</main>
	)
}
