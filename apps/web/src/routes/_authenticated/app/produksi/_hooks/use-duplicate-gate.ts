import { useQuery } from "@tanstack/react-query"
import { useSelector } from "@tanstack/react-store"
import { pushToast } from "@web/components/ui"
import {
	ApiError,
	approvalListQueryOptions,
	toUserMessage,
	useApproveNow,
	useDecideApproval,
} from "@web/libs/api"
import { duplicatesQueryOptions, useRequestRemoval } from "../_apis/sales.ts"
import { formatCount } from "../_data/format.ts"
import { toGateView } from "../_data/sale-view.ts"
import { duplicateStore, ignoreDuplicates } from "../_stores/duplicate-store.ts"

function removalProblem(error: unknown): string {
	const isGone =
		error instanceof ApiError && error.errors.some((issue) => issue.code === "NO_DUPLICATES")
	return isGone ? "Tidak ada baris penjualan ganda untuk dihapus." : toUserMessage(error)
}

export function useDuplicateGate() {
	const duplicates = useQuery(duplicatesQueryOptions())
	const approvals = useQuery(approvalListQueryOptions("pending"))
	const ignored = useSelector(duplicateStore, (state) => state.ignored)
	const request = useRequestRemoval()
	const waiting = approvals.data?.find((entry) => entry.kind === "delete_duplicate_sales")
	const count = duplicates.data?.count ?? 0
	const hasFailed = duplicates.isError || approvals.isError
	const isLoaded = Boolean(duplicates.data && approvals.data)
	const hasDuplicates = isLoaded && count > 0

	const remove = useApproveNow(async () => waiting ?? (await request.mutateAsync()), {
		onDecided: () =>
			pushToast({
				kind: "success",
				title: `${formatCount(count)} baris ganda dihapus`,
				text: "Prioritas produksi dihitung ulang dari data bersih",
			}),
		onFailed: (error) => {
			void duplicates.refetch()
			pushToast({ kind: "danger", title: "Baris ganda belum dihapus", text: removalProblem(error) })
		},
	})
	const keep = useDecideApproval({
		onDecided: () => undefined,
		onFailed: (error) =>
			pushToast({ kind: "danger", title: "Pilihanmu belum tersimpan", text: toUserMessage(error) }),
	})

	return {
		isLoading: !isLoaded && !hasFailed,
		hasFailed: !isLoaded && hasFailed,
		isClean: isLoaded && count === 0,
		gate:
			hasDuplicates && count !== ignored ? toGateView(count, duplicates.data?.rows ?? []) : null,
		isRemoving: remove.isPending,
		remove: () => {
			if (!remove.isPending) remove.mutate(undefined)
		},
		keep: () => {
			ignoreDuplicates(count)
			if (waiting) keep.mutate({ id: waiting.id, decision: "reject" })
			pushToast({
				kind: "info",
				title: "Baris ganda dibiarkan",
				text: "Kamu bisa menghapusnya nanti",
			})
		},
		retry: () => {
			void duplicates.refetch()
			void approvals.refetch()
		},
	}
}
