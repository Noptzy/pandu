import { Link } from "@tanstack/react-router"

export function NotFoundPage() {
	return (
		<main>
			<h1>Halaman ini tidak ditemukan</h1>
			<p>
				Alamatnya mungkin salah ketik, atau halamannya sudah dipindah. Kembali ke beranda untuk
				melanjutkan.
			</p>
			<Link to="/">Kembali ke beranda</Link>
		</main>
	)
}
