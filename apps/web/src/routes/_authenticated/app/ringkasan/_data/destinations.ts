import { linkOptions } from "@tanstack/react-router"

export const DESTINATIONS = {
	peta: linkOptions({ to: "/app/peta", search: {} }),
	incaran: linkOptions({ to: "/app/peta", search: { tab: "incaran" } }),
	banding: linkOptions({ to: "/app/peta", search: { tab: "banding" } }),
	produksi: linkOptions({ to: "/app/produksi", search: {} }),
	menu: linkOptions({ to: "/app/produksi", search: { tab: "menu" } }),
	penjualan: linkOptions({ to: "/app/produksi", search: { tab: "penjualan" } }),
	asisten: linkOptions({ to: "/app/chat" }),
} as const

export type Destination = keyof typeof DESTINATIONS

export type Source<T> = { data: T | undefined; isFailed: boolean }
