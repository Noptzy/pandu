import { useQuery } from "@tanstack/react-query"
import { pushToast } from "@web/components/ui"
import { toUserMessage } from "@web/libs/api"
import { useState } from "react"
import { priorityQueryOptions, useSaveWeights, weightsQueryOptions } from "../_apis/production.ts"
import {
	asChoice,
	CHOICE_LABELS,
	CRITERIA,
	type CriterionKey,
	PRESET_IDS,
	PRESET_WEIGHTS,
	type WeightChoice,
	type WeightMap,
} from "../_constants/criteria.ts"
import { describeFailure } from "../_data/load-failure.ts"
import { previewRanking } from "../_data/ranking-preview.ts"
import { balanceWeights, sliderMax, totalWeight, toWeightMap } from "../_data/weight-balance.ts"

type Anchor = { key: CriterionKey; weights: WeightMap }
type Draft = { choice: WeightChoice; weights: WeightMap; anchor: Anchor | null }

const CHOICES = [...PRESET_IDS, "custom" as const].map((id) => ({ id, label: CHOICE_LABELS[id] }))

export function useWeights() {
	const saved = useQuery(weightsQueryOptions())
	const priority = useQuery(priorityQueryOptions())
	const save = useSaveWeights()
	const [draft, setDraft] = useState<Draft | null>(null)
	const stored: Draft | null = saved.data
		? {
				choice: asChoice(saved.data.preset),
				weights: toWeightMap(saved.data.weights),
				anchor: null,
			}
		: null
	const current = draft ?? stored

	const choose = (id: string) => {
		if (!current) return
		const choice = asChoice(id)
		const weights = choice === "custom" ? current.weights : PRESET_WEIGHTS[choice]
		setDraft({ choice, weights, anchor: null })
	}

	const change = (key: CriterionKey, value: number) => {
		if (!current) return
		const anchor = current.anchor?.key === key ? current.anchor : { key, weights: current.weights }
		const weights = balanceWeights(anchor.weights, key, value)
		if (weights === current.weights) return
		setDraft({ choice: "custom", weights, anchor })
	}

	const submit = () => {
		if (!current || save.isPending) return
		const payload =
			current.choice === "custom" ? { weights: current.weights } : { preset: current.choice }
		save.mutate(payload, {
			onSuccess: () => {
				setDraft((latest) => (latest === draft ? null : latest))
				pushToast({
					kind: "success",
					title: "Bobot disimpan",
					text: "Prioritas besok dihitung ulang dengan bobot ini",
				})
			},
			onError: (error) =>
				pushToast({ kind: "danger", title: "Bobot belum tersimpan", text: toUserMessage(error) }),
		})
	}

	const ranking = current && priority.data ? previewRanking(priority.data, current.weights) : null
	const isDirty =
		current !== null &&
		stored !== null &&
		(current.choice !== stored.choice ||
			CRITERIA.some(({ key }) => current.weights[key] !== stored.weights[key]))

	return {
		isLoading: saved.isPending,
		failure: !saved.data && saved.isError ? describeFailure(saved.error) : null,
		isRetrying: saved.isFetching,
		retry: () => {
			void saved.refetch()
		},
		isReady: current !== null,
		choices: CHOICES,
		choice: current?.choice ?? "terlaris",
		total: current ? totalWeight(current.weights) : 0,
		max: current ? sliderMax(current.weights) : 0,
		fields: CRITERIA.map((criterion) => ({
			key: criterion.key,
			label: criterion.label,
			hint: criterion.isCost ? "Makin rendah makin baik" : "Makin tinggi makin baik",
			value: current?.weights[criterion.key] ?? 0,
		})),
		change,
		choose,
		reset: () => choose("terlaris"),
		submit,
		isSaving: save.isPending,
		isDirty,
		ranking: ranking ?? [],
		isRankingLoading: priority.isPending,
		rankingNotice: rankingNotice(priority.isError && !priority.data, priority.data, ranking),
	}
}

export type WeightsView = ReturnType<typeof useWeights>

function rankingNotice(
	isFailed: boolean,
	priority: { items: unknown[] } | undefined,
	ranking: unknown[] | null,
): string | null {
	if (isFailed) return "Urutan menu belum bisa dimuat. Bobot tetap bisa diubah dan disimpan."
	if (!priority) return null
	if (priority.items.length === 0) return "Tambahkan menu dulu supaya urutannya bisa dihitung."
	if (ranking === null) return "Simpan bobot ini dulu untuk melihat urutan menunya."
	return null
}
