import { pushToast } from "@web/components/ui"
import { ApiError, toUserMessage } from "@web/libs/api"
import { useRef, useState } from "react"
import { useCommitImport, usePreviewImport } from "../_apis/sales.ts"
import { formatCount } from "../_data/format.ts"
import { importFileProblem, toBase64, UNREADABLE_FILE } from "../_data/import-file.ts"
import { toPreviewView } from "../_data/import-view.ts"

const PICK_LABELS = {
	ready: "Pilih file CSV atau Excel",
	checking: "Sedang memeriksa file",
} as const

const STALE_PREVIEW = new Set(["IMPORT_TOKEN_INVALID", "MENU_CHANGED"])

function isStale(error: unknown): boolean {
	return error instanceof ApiError && error.errors.some((issue) => STALE_PREVIEW.has(issue.code))
}

export function useSalesImport() {
	const preview = usePreviewImport()
	const commit = useCommitImport()
	const [problem, setProblem] = useState<string | null>(null)
	const [isReading, setReading] = useState(false)
	const attempt = useRef(0)

	const pick = async (file: File) => {
		attempt.current += 1
		const current = attempt.current
		preview.reset()
		const refused = importFileProblem(file)
		setProblem(refused)
		setReading(!refused)
		if (refused) return
		const contentBase64 = await toBase64(file).catch(() => null)
		if (current !== attempt.current) return
		setReading(false)
		if (contentBase64 === null) return setProblem(UNREADABLE_FILE)
		preview.mutate(
			{ fileName: file.name, contentBase64 },
			{ onError: (error) => setProblem(toUserMessage(error)) },
		)
	}

	const save = () => {
		if (!preview.data || commit.isPending) return
		commit.mutate(preview.data.token, {
			onSuccess: (result) => {
				pushToast({
					kind: "success",
					title: `${formatCount(result.imported)} baris penjualan disimpan`,
					text: "Prioritas produksi dihitung ulang",
				})
				preview.reset()
			},
			onError: (error) => {
				const text = toUserMessage(error)
				pushToast({ kind: "danger", title: "Penjualan belum disimpan", text })
				if (!isStale(error)) return
				preview.reset()
				setProblem(text)
			},
		})
	}

	const isChecking = isReading || preview.isPending
	return {
		pickLabel: PICK_LABELS[isChecking ? "checking" : "ready"],
		view: preview.data ? toPreviewView(preview.data) : null,
		problem,
		isChecking,
		isSaving: commit.isPending,
		pick: (file: File) => void pick(file),
		save,
		cancel: () => {
			if (commit.isPending) return
			preview.reset()
		},
	}
}

export type SalesImportModel = ReturnType<typeof useSalesImport>
