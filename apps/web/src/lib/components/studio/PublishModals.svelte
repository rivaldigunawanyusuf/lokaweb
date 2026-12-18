<script lang="ts">
	import { AlertTriangle, Check, CheckCircle2, Copy, Download, ExternalLink, ShieldCheck } from 'lucide-svelte';
	import { SOURCE_LABELS, type SiteSpec } from '$lib/types/site';
	import { slugify } from '$lib/utils/format';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';
	import QrStandeeCard from '$lib/components/ui/QrStandeeCard.svelte';
	import { SITE_HOST } from '$lib/utils/siteHost';

	interface Props {
		publishOpen: boolean;
		toolkitOpen: boolean;
		siteId: string;
		slug: string | null;
		spec: SiteSpec;
		onclosepublish: () => void;
		onclosetoolkit: () => void;
		onjumpproducts: () => void;
		onpublished: (slug: string, updated: SiteSpec) => void;
	}

	let {
		publishOpen,
		toolkitOpen,
		siteId,
		slug,
		spec,
		onclosepublish,
		onclosetoolkit,
		onjumpproducts,
		onpublished
	}: Props = $props();

	let step = $state<1 | 2>(1);
	let confirmed = $state(false);
	let draftSlug = $state('');
	let whatsapp = $state('');
	let slugStatus = $state({ checking: false, available: true, reason: '' });
	let publishing = $state(false);
	let errorMsg = $state('');
	let copiedKey = $state<string | null>(null);

	$effect(() => {
		if (publishOpen) {
			step = 1;
			draftSlug = slug || slugify(spec.business.name) || 'usaha-saya';
			whatsapp = spec.business.whatsapp || '';
			errorMsg = '';
		}
	});

	$effect(() => {
		if (!publishOpen || step !== 2) return;
		const cleaned = slugify(draftSlug);
		const timer = setTimeout(async () => {
			if (cleaned.length < 3) {
				slugStatus = { checking: false, available: false, reason: 'Minimal 3 karakter.' };
				return;
			}
			slugStatus = { checking: true, available: false, reason: 'Memeriksa ketersediaan...' };
			const res = await fetch(`/api/sites/check-slug?slug=${encodeURIComponent(cleaned)}&excludeId=${encodeURIComponent(siteId)}`);
			const d = await res.json().catch(() => null);
			slugStatus = { checking: false, available: Boolean(d?.available), reason: d?.reason || '' };
		}, 280);
		return () => clearTimeout(timer);
	});

	let unpricedCount = $derived(spec.products.filter((p) => !p.hidden && p.price <= 0).length);
	let blocksPublish = $derived(spec.business.mode !== 'export_b2b' && unpricedCount > 0);
	let fullUrl = $derived(typeof window !== 'undefined' && slug ? `${window.location.origin}/s/${slug}` : `https://${SITE_HOST}/s/${slug ?? ''}`);

	async function doPublish() {
		errorMsg = '';
		publishing = true;
		try {
			const res = await fetch(`/api/sites/${siteId}/publish`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ slug: slugify(draftSlug), whatsapp: whatsapp.trim(), ownerConfirmed: confirmed })
			});
			const d = await res.json().catch(() => null);
			if (!res.ok || !d?.site) {
				errorMsg = d?.error || 'Belum dapat menayangkan website.';
				return;
			}
			onpublished(d.site.slug, d.site.spec);
		} finally {
			publishing = false;
		}
	}

	async function copyText(key: string, text: string) {
		try {
			await navigator.clipboard.writeText(text);
			copiedKey = key;
			setTimeout(() => (copiedKey = null), 2000);
		} catch {
			copiedKey = null;
		}
	}
</script>

<ModalDialog
	open={publishOpen}
	title={step === 1 ? 'Periksa Sebelum Tayang' : 'Atur Alamat & WhatsApp'}
	subtitle={step === 1 ? 'Pastikan seluruh informasi dan harga sudah akurat.' : 'Pilih tautan resmi yang mudah dibagikan.'}
	onclose={onclosepublish}
>
	{#if step === 1}
		<div class="space-y-4">
			<div class="divide-y divide-line rounded-xl border border-line bg-canvas">
				{#each [
					{ l: 'Nama Usaha', v: spec.business.name, k: 'name' },
					{ l: 'Kota & Zona', v: `${spec.business.location.city || 'Belum diisi'} (${spec.business.timezone})`, k: 'location' },
					{ l: 'Katalog Tampil', v: `${spec.products.filter((p) => !p.hidden).length} item`, k: 'products' }
				] as row}
					<div class="flex items-center justify-between gap-3 px-4 py-3 text-sm">
						<div><p class="text-xs text-ink-muted">{row.l}</p><p class="font-medium text-ink">{row.v}</p></div>
						<span class="rounded-full bg-tonal px-2.5 py-0.5 text-[11px] font-semibold text-ink-secondary">{SOURCE_LABELS[spec.meta.sources[row.k] ?? 'ai']}</span>
					</div>
				{/each}
			</div>

			{#if blocksPublish}
				<div class="flex items-start gap-2.5 rounded-xl border border-danger/35 bg-danger-bg p-3.5 text-xs text-ink">
					<AlertTriangle class="mt-0.5 h-4 w-4 shrink-0 text-danger" aria-hidden="true" />
					<div>
						<p class="font-semibold text-danger">Masih ada {unpricedCount} produk tampil tanpa harga.</p>
						<p class="mt-0.5 text-ink-secondary">Isi harga atau sembunyikan produk terlebih dahulu sebelum menayangkan.</p>
						<button type="button" onclick={() => { onclosepublish(); onjumpproducts(); }} class="mt-1.5 font-semibold text-accent-ink underline">Lengkapi di tab Produk</button>
					</div>
				</div>
			{:else if spec.business.mode === 'export_b2b' && unpricedCount > 0}
				<div class="flex items-start gap-2.5 rounded-xl border border-accent/30 bg-accent-tint/60 p-3.5 text-xs text-ink">
					<ShieldCheck class="mt-0.5 h-4 w-4 shrink-0 text-accent-ink" aria-hidden="true" />
					<p>Mode ekspor B2B mengizinkan {unpricedCount} produk tanpa harga tetap agar buyer dapat mengajukan penawaran (RFQ).</p>
				</div>
			{/if}

			<label class="flex cursor-pointer items-start gap-3 rounded-xl border border-line bg-surface p-3.5">
				<input type="checkbox" bind:checked={confirmed} class="mt-0.5 h-4 w-4 accent-[var(--accent)]" />
				<span class="text-xs leading-relaxed text-ink">Saya sudah memeriksa data usaha dan harga. Konten bebas dari penipuan, judi, pinjol ilegal, maupun SARA.</span>
			</label>
		</div>
	{:else}
		<div class="space-y-4">
			<label class="block text-sm font-medium text-ink">Alamat Website Publik
				<div class="mt-1.5 flex overflow-hidden rounded-xl border border-control bg-surface">
					<span class="border-r border-line bg-tonal px-3 py-3 text-xs font-medium text-ink-muted"><span class="hidden sm:inline">{SITE_HOST}</span>/s/</span>
					<input type="text" value={draftSlug} oninput={(e) => (draftSlug = e.currentTarget.value.toLowerCase().replace(/[^a-z0-9-]/g, '-'))} class="min-h-[46px] flex-1 bg-transparent px-3 text-sm text-ink outline-none" />
				</div>
			</label>
			<p class="text-xs {slugStatus.checking ? 'text-ink-muted' : slugStatus.available ? 'text-success' : 'text-danger'}">{slugStatus.reason}</p>

			<label class="block text-sm font-medium text-ink">Nomor WhatsApp Pesanan
				<input type="tel" inputmode="numeric" bind:value={whatsapp} placeholder="0812xxxxxxxx" class="mt-1.5 min-h-[48px] w-full rounded-xl border border-control bg-surface px-4 text-sm text-ink" />
			</label>
			<p class="flex items-center gap-1.5 text-xs text-ink-muted"><ShieldCheck class="h-3.5 w-3.5 text-success" aria-hidden="true" />Nomor ini tidak dikirim ke layanan AI eksternal.</p>
			{#if errorMsg}<p role="alert" class="rounded-lg bg-danger-bg px-3 py-2 text-xs font-medium text-danger">{errorMsg}</p>{/if}
		</div>
	{/if}

	{#snippet footer()}
		{#if step === 1}
			<button type="button" onclick={onclosepublish} class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink">Kembali</button>
			<button type="button" disabled={!confirmed || blocksPublish} onclick={() => (step = 2)} class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white disabled:opacity-50">Lanjut ke Alamat</button>
		{:else}
			<button type="button" onclick={() => (step = 1)} class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink">Kembali</button>
			<button type="button" disabled={publishing || !slugStatus.available} onclick={doPublish} class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white disabled:opacity-50">{publishing ? 'Menayangkan...' : 'Tayangkan Sekarang'}</button>
		{/if}
	{/snippet}
</ModalDialog>

<ModalDialog
	open={toolkitOpen && Boolean(slug)}
	title="Website Sudah Tayang!"
	subtitle="Bagikan tautan, cetak kartu QR meja A6, atau unduh HTML mandiri."
	size="lg"
	onclose={onclosetoolkit}
>
	<div class="grid grid-cols-1 gap-6 md:grid-cols-2">
		<div class="space-y-4">
			<div class="flex items-start gap-2.5 rounded-xl border border-success/30 bg-success-bg p-4 text-sm text-ink">
				<CheckCircle2 class="mt-0.5 h-5 w-5 shrink-0 text-success" aria-hidden="true" />
				<div class="min-w-0">
					<p class="font-semibold">Tautan aktif untuk publik</p>
					<p class="mt-1 break-all text-xs text-ink-secondary">{fullUrl}</p>
				</div>
			</div>
			<div class="space-y-2.5">
				<button type="button" onclick={() => copyText('url', fullUrl)} class="flex min-h-[44px] w-full items-center justify-between rounded-xl border border-control bg-surface px-4 text-sm font-medium text-ink hover:bg-tonal">
					<span>Salin Tautan Website</span>
					{#if copiedKey === 'url'}<Check class="h-4 w-4 text-success" aria-hidden="true" />{:else}<Copy class="h-4 w-4" aria-hidden="true" />{/if}
				</button>
				<button type="button" onclick={() => copyText('ig', `Katalog resmi ${spec.business.name}: ${fullUrl}`)} class="flex min-h-[44px] w-full items-center justify-between rounded-xl border border-line bg-canvas px-4 text-sm font-medium text-ink">
					<span>Salin untuk Bio Instagram</span>
					{#if copiedKey === 'ig'}<Check class="h-4 w-4 text-success" aria-hidden="true" />{:else}<Copy class="h-4 w-4" aria-hidden="true" />{/if}
				</button>
			</div>
		</div>
		{#if slug}
			<QrStandeeCard businessName={spec.business.name} city={spec.business.location.city} url={fullUrl} showCopyButton={false} />
		{/if}
	</div>
	{#snippet footer()}
		<a href="/api/sites/{siteId}/export-html" class="inline-flex min-h-[44px] items-center gap-2 rounded-xl border border-control px-4 text-sm font-medium text-ink hover:bg-tonal"><Download class="h-4 w-4" aria-hidden="true" />Unduh HTML Mandiri</a>
		{#if slug}
			<a href="/s/{slug}" target="_blank" rel="noopener noreferrer" class="inline-flex min-h-[44px] items-center gap-2 rounded-xl bg-accent px-5 text-sm font-semibold text-white">Buka Website<ExternalLink class="h-4 w-4" aria-hidden="true" /></a>
		{/if}
	{/snippet}
</ModalDialog>
