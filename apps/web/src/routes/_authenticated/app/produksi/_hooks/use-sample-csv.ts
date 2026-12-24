import { useQueryClient } from "@tanstack/react-query"
import { pushToast } from "@web/components/ui"
import { toUserMessage } from "@web/libs/api"
import { useState } from "react"
import { menuOptionsQueryOptions } from "../_apis/menu.ts"
import { downloadText } from "../_data/download-text.ts"
import { buildSampleCsv, SAMPLE_FILE_NAME } from "../_data/sample-csv.ts"

export function useSampleCsv() {
	const client = useQueryClient()
	const [isPreparing, setPreparing] = useState(false)
	const download = async () => {
		setPreparing(true)
		try {
			const menu = await client.ensureQueryData(menuOptionsQueryOptions())
			downloadText(SAMPLE_FILE_NAME, buildSampleCsv(menu), "text/csv;charset=utf-8")
			pushToast({
				kind: "success",
				title: "Contoh CSV diunduh",
				text:
					menu.length > 0
						? "Ganti isinya dengan penjualanmu, lalu impor"
						: "Isi dulu daftar menu supaya nama produknya cocok",
			})
		} catch (error) {
			pushToast({ kind: "danger", title: "Contoh belum bisa dibuat", text: toUserMessage(error) })
		} finally {
			setPreparing(false)
		}
	}
	return {
		isPreparing,
		download: () => {
			if (!isPreparing) void download()
		},
	}
}
