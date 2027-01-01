import { Button, Card, CardBody, Slider, Spinner } from "@web/components/ui"
import { WEIGHT_STEP } from "@web/routes/_authenticated/app/produksi/_data/weight-balance.ts"
import type { WeightsView } from "@web/routes/_authenticated/app/produksi/_hooks/use-weights.ts"
import type { ReactElement } from "react"
import { GlideRadioPills } from "../glide-pills.tsx"

export function WeightsForm(props: { view: WeightsView }): ReactElement {
	const { view } = props
	return (
		<Card>
			<div className="flex flex-wrap items-center justify-between gap-4 px-5 pt-[18px] pb-3.5">
				<GlideRadioPills
					label="Pilihan bobot"
					layoutId="weights-preset-pill"
					items={view.choices}
					value={view.choice}
					onChange={view.choose}
					className="max-[640px]:grid max-[640px]:grid-cols-2"
				/>
				<span className="text-[14px] font-semibold text-text-muted">Total {view.total}</span>
			</div>
			<CardBody className="grid grid-cols-2 gap-x-10 gap-y-[22px] max-[860px]:grid-cols-1">
				{view.fields.map((field) => (
					<Slider
						key={field.key}
						label={field.label}
						hint={field.hint}
						value={field.value}
						maxValue={view.max}
						step={WEIGHT_STEP}
						onChange={(value) => view.change(field.key, value)}
					/>
				))}
				<div className="col-span-full flex flex-wrap items-center gap-2">
					<Button
						variant="primary"
						isPending={view.isSaving}
						isDisabled={!view.isDirty}
						onPress={view.submit}
					>
						Simpan bobot
						{view.isSaving && <Spinner />}
					</Button>
					<Button variant="ghost" onPress={view.reset}>
						Kembalikan ke fokus terlaris
					</Button>
					<p role="status" className="text-[13px] text-warn">
						{view.isDirty && "Perubahan belum disimpan"}
					</p>
				</div>
			</CardBody>
		</Card>
	)
}
