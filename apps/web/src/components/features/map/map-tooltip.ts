import { formatWhole } from "@web/utils/number-format.ts"
import type { AreaMetric, AreaMode } from "./map-types.ts"

const ESCAPES: Record<string, string> = {
	"&": "&amp;",
	"<": "&lt;",
	">": "&gt;",
	'"': "&quot;",
	"'": "&#39;",
}

const CATEGORY_LABELS: Record<string, string> = {
	cafe: "Kafe",
	restaurant: "Restoran",
	snack: "Kedai camilan",
}

export function escapeHtml(value: string): string {
	return value.replace(/[&<>"']/g, (character) => ESCAPES[character] ?? character)
}

function tooltip(title: string, detail: string | null): string {
	const line = detail === null ? "" : `<span>${escapeHtml(detail)}</span>`
	return `<div class="pk-tip"><b>${escapeHtml(title)}</b>${line}</div>`
}

function metricDetail(mode: AreaMode, metric: AreaMetric): string {
	const value = formatWhole(metric.value)
	if (mode === "sebaran") return `${value} titik per km²`
	return `Skor ${value} · peringkat ${formatWhole(metric.rank)}`
}

export function areaTooltip(name: string, mode: AreaMode, metric: AreaMetric | undefined): string {
	return tooltip(name, metric ? metricDetail(mode, metric) : null)
}

export function pointTooltip(
	name: string | null | undefined,
	category: string | undefined,
): string {
	const label = category === undefined ? undefined : CATEGORY_LABELS[category]
	return tooltip(name || "Tanpa nama", label ?? null)
}
