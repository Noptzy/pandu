import { Button, Card, ReviewList, Spinner } from "@web/components/ui"
import { useDuplicateGate } from "@web/routes/_authenticated/app/produksi/_hooks/use-duplicate-gate.ts"
import type { ReactElement } from "react"

export function DuplicateGate(): ReactElement {
	const view = useDuplicateGate()
	return (
		<>
			{view.gate && (
				<section
					aria-label="Menunggu izinmu"
					className="rounded-lg border border-accent-line bg-accent-soft p-5"
				>
					<h4 className="text-[16px] leading-[22px]">{view.gate.title}</h4>
					<p className="mt-1 text-text-muted">
						Asisten menemukan baris yang sama persis, jadi penjualannya terhitung dua kali.
					</p>
					<ReviewList rows={view.gate.rows} tone="accent" className="mt-2.5 mb-3.5" />
					{view.gate.moreNote && (
						<p className="-mt-1.5 mb-3.5 text-[13px] text-text-muted">{view.gate.moreNote}</p>
					)}
					<div className="flex flex-wrap gap-2">
						<Button variant="primary" isPending={view.isRemoving} onPress={view.remove}>
							Hapus baris ganda
							{view.isRemoving && <Spinner />}
						</Button>
						<Button variant="ghost" isDisabled={view.isRemoving} onPress={view.keep}>
							Biarkan
						</Button>
					</div>
				</section>
			)}
			{view.isClean && (
				<Card className="px-5 pt-[18px] pb-5">
					<b className="font-semibold">Data penjualan bersih</b>
					<p className="text-text-muted">
						Tidak ada baris ganda. Urutan produksi memakai data ini.
					</p>
				</Card>
			)}
			{view.isLoading && (
				<Card className="px-5 py-[18px]">
					<p role="status" className="text-text-muted">
						Memeriksa baris ganda…
					</p>
				</Card>
			)}
			{view.hasFailed && (
				<Card className="grid justify-items-start gap-3 px-5 py-[18px]">
					<p role="alert" className="text-text-muted">
						Baris ganda belum bisa diperiksa.
					</p>
					<Button icon="refresh" onPress={view.retry}>
						Coba lagi
					</Button>
				</Card>
			)}
		</>
	)
}
