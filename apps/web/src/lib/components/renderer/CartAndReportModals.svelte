<script lang="ts">
	import { Check, Copy, MessageCircle, Minus, Plus, Trash2 } from 'lucide-svelte';
	import { FULFILLMENT_LABELS, PAYMENT_LABELS, type SiteProduct, type SiteSpec } from '$lib/types/site';
	import { buildOrderMessage, buildWhatsAppUrl, formatRupiah } from '$lib/utils/format';
	import ModalDialog from '$lib/components/ui/ModalDialog.svelte';

	interface Props {
		cartOpen: boolean;
		reportOpen: boolean;
		spec: SiteSpec;
		items: Array<{ product: SiteProduct; qty: number }>;
		lang: 'id' | 'en';
		mode: 'preview' | 'showcase' | 'live';
		slug?: string | null;
		onupdateqty: (productId: string, delta: number) => void;
		onclearcart: () => void;
		onclosecart: () => void;
		onclosereport: () => void;
		ontrackwa?: () => void;
	}

	let {
		cartOpen,
		reportOpen,
		spec,
		items,
		lang,
		mode,
		slug = null,
		onupdateqty,
		onclearcart,
		onclosecart,
		onclosereport,
		ontrackwa
	}: Props = $props();

	let isEn = $derived(lang === 'en');
	let customerName = $state('');
	let customerContact = $state('');
	let fulfillment = $state('');
	let payment = $state('');
	let notes = $state('');
	let previewText = $state<string | null>(null);
	let copied = $state(false);
	let submitting = $state(false);

	let reportReason = $state('Penipuan atau info palsu');
	let reportNote = $state('');
	let reportSent = $state(false);

	$effect(() => {
		if (!fulfillment) fulfillment = FULFILLMENT_LABELS[spec.business.fulfillment[0] ?? 'ambil'];
		if (!payment) payment = PAYMENT_LABELS[spec.business.payment[0] ?? 'tunai'];
	});

	let totalAmount = $derived(items.reduce((acc, i) => acc + i.product.price * i.qty, 0));

	async function handleCheckout() {
		if (!items.length) return;
		const url = typeof window !== 'undefined' && slug ? `${window.location.origin}/s/${slug}` : '';
		const msg = buildOrderMessage(spec, items, {
			customerName: customerName.trim() || 'Pelanggan',
			fulfillment,
			payment,
			notes,
			siteUrl: url
		});
		const waUrl = buildWhatsAppUrl(spec.business.whatsapp, msg);

		submitting = true;
		if (mode === 'live' && slug) {
			try {
				await fetch(`/api/public/${encodeURIComponent(slug)}/inquiries`, {
					method: 'POST',
					headers: { 'Content-Type': 'application/json' },
					body: JSON.stringify({
						type: 'order',
						buyerName: customerName.trim() || 'Pembeli WhatsApp',
						buyerContact: customerContact.trim() || 'Via WhatsApp',
						summary: items.map((i) => `${i.qty}x ${i.product.name}`).join(', '),
						totalAmount,
						details: { items: items.map((i) => ({ name: i.product.name, qty: i.qty, price: i.product.price })), fulfillment, payment, notes }
					})
				});
				ontrackwa?.();
			} catch {
				// allow WhatsApp fallback
			}
		}
		submitting = false;
		previewText = msg;
		if (mode === 'live' && waUrl) window.open(waUrl, '_blank', 'noopener,noreferrer');
	}

	async function copyMsg() {
		if (!previewText) return;
		try {
			await navigator.clipboard.writeText(previewText);
			copied = true;
			setTimeout(() => (copied = false), 2000);
		} catch {
			copied = false;
		}
	}

	async function sendReport() {
		if (slug && mode === 'live') {
			await fetch(`/api/public/${encodeURIComponent(slug)}/report`, {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ reason: reportReason, note: reportNote })
			}).catch(() => {});
		}
		reportSent = true;
	}
</script>

<ModalDialog
	open={cartOpen}
	title={isEn ? 'Your Order' : 'Keranjang Pesanan'}
	subtitle={spec.business.name}
	onclose={() => {
		previewText = null;
		onclosecart();
	}}
>
	{#if previewText}
		<div class="space-y-4">
			<div class="rounded-xl border border-success/30 bg-success-bg p-4 text-sm text-ink">
				{mode === 'live' ? 'Pesanan tercatat! Jika WhatsApp belum terbuka otomatis, salin pesan berikut:' : 'Mode pratinjau: ini format pesan rapi yang diterima WhatsApp kamu.'}
			</div>
			<pre class="whitespace-pre-wrap break-words rounded-xl border border-line bg-tonal p-4 font-sans text-sm text-ink">{previewText}</pre>
		</div>
	{:else if items.length === 0}
		<p class="py-8 text-center text-sm text-ink-secondary">{isEn ? 'Your cart is empty.' : 'Keranjang masih kosong.'}</p>
	{:else}
		<div class="space-y-5">
			<ul class="divide-y divide-line rounded-xl border border-line">
				{#each items as item (item.product.id)}
					<li class="flex items-center justify-between gap-3 p-3.5">
						<div class="min-w-0">
							<p class="truncate text-sm font-semibold text-ink">{item.product.name}</p>
							<p class="tabular-nums text-xs text-ink-muted">{formatRupiah(item.product.price)}</p>
						</div>
						<div class="flex shrink-0 items-center gap-1.5">
							<button type="button" onclick={() => onupdateqty(item.product.id, -1)} aria-label="Kurangi" class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line text-ink">
								{#if item.qty <= 1}<Trash2 class="h-3.5 w-3.5 text-danger" aria-hidden="true" />{:else}<Minus class="h-3.5 w-3.5" aria-hidden="true" />{/if}
							</button>
							<span class="tabular-nums w-7 text-center text-sm font-semibold text-ink">{item.qty}</span>
							<button type="button" onclick={() => onupdateqty(item.product.id, 1)} aria-label="Tambah" class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-line text-ink">
								<Plus class="h-3.5 w-3.5" aria-hidden="true" />
							</button>
						</div>
					</li>
				{/each}
			</ul>

			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<input type="text" bind:value={customerName} placeholder={isEn ? 'Your Name' : 'Nama Pemesan'} class="min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
				<input type="tel" inputmode="numeric" bind:value={customerContact} placeholder="No. WA (opsional)" class="min-h-[44px] w-full rounded-xl border border-control bg-canvas px-3 text-sm text-ink" />
			</div>

			<div class="space-y-2">
				<p class="text-xs font-medium text-ink">Cara terima pesanan</p>
				<div class="flex flex-wrap gap-2">
					{#each spec.business.fulfillment as f}
						{@const lbl = FULFILLMENT_LABELS[f]}
						<label class="inline-flex min-h-[38px] cursor-pointer items-center gap-2 rounded-lg border px-3 text-xs font-medium {fulfillment === lbl ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink'}">
							<input type="radio" bind:group={fulfillment} value={lbl} class="accent-[var(--accent)]" />{lbl}
						</label>
					{/each}
				</div>
			</div>

			<div class="space-y-2">
				<p class="text-xs font-medium text-ink">Pembayaran</p>
				<div class="flex flex-wrap gap-2">
					{#each spec.business.payment as p}
						{@const lbl = PAYMENT_LABELS[p]}
						<label class="inline-flex min-h-[38px] cursor-pointer items-center gap-2 rounded-lg border px-3 text-xs font-medium {payment === lbl ? 'border-accent bg-accent-tint text-accent-ink' : 'border-line bg-surface text-ink'}">
							<input type="radio" bind:group={payment} value={lbl} class="accent-[var(--accent)]" />{lbl}
						</label>
					{/each}
				</div>
			</div>

			<textarea rows={2} bind:value={notes} placeholder="Catatan tambahan (opsional)" class="w-full rounded-xl border border-control bg-canvas p-3 text-sm text-ink"></textarea>
		</div>
	{/if}

	{#snippet footer()}
		{#if previewText}
			<button type="button" onclick={copyMsg} class="inline-flex min-h-[44px] items-center gap-2 rounded-xl border border-control px-4 text-sm font-medium text-ink">
				{#if copied}<Check class="h-4 w-4 text-success" aria-hidden="true" />Tersalin{:else}<Copy class="h-4 w-4" aria-hidden="true" />Salin Pesan{/if}
			</button>
			<button type="button" onclick={() => { onclearcart(); previewText = null; onclosecart(); }} class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white">Selesai</button>
		{:else if items.length > 0}
			<div class="flex w-full flex-wrap items-center justify-between gap-3">
				<div>
					<p class="text-xs text-ink-muted">Total sementara</p>
					<p class="tabular-nums text-lg font-semibold text-ink">{formatRupiah(totalAmount)}</p>
				</div>
				<button type="button" onclick={handleCheckout} disabled={submitting} class="inline-flex min-h-[46px] items-center gap-2 rounded-xl bg-[#15803d] px-5 text-sm font-semibold text-white hover:bg-[#166534] disabled:opacity-60">
					<MessageCircle class="h-4 w-4" aria-hidden="true" />{submitting ? 'Menyiapkan...' : 'Pesan lewat WhatsApp'}
				</button>
			</div>
		{/if}
	{/snippet}
</ModalDialog>

<ModalDialog
	open={reportOpen}
	title="Laporkan Situs Ini"
	size="sm"
	onclose={() => {
		reportSent = false;
		onclosereport();
	}}
>
	{#if reportSent}
		<p class="text-sm text-ink-secondary">Terima kasih, laporanmu akan ditinjau tim moderasi.</p>
	{:else}
		<div class="space-y-3">
			{#each ['Penipuan atau info palsu', 'Konten tidak pantas / SARA / judi', 'Penyalahgunaan merek atau nomor orang lain'] as opt}
				<label class="flex cursor-pointer items-center gap-2.5 text-sm text-ink">
					<input type="radio" bind:group={reportReason} value={opt} class="accent-[var(--accent)]" />{opt}
				</label>
			{/each}
			<textarea rows={2} bind:value={reportNote} placeholder="Keterangan tambahan (opsional)" class="w-full rounded-xl border border-control bg-canvas p-3 text-sm text-ink"></textarea>
		</div>
	{/if}
	{#snippet footer()}
		{#if reportSent}
			<button type="button" onclick={() => { reportSent = false; onclosereport(); }} class="min-h-[44px] rounded-xl bg-accent px-5 text-sm font-semibold text-white">Tutup</button>
		{:else}
			<button type="button" onclick={onclosereport} class="min-h-[44px] rounded-xl border border-control px-4 text-sm font-medium text-ink">Batal</button>
			<button type="button" onclick={sendReport} class="min-h-[44px] rounded-xl bg-danger px-4 text-sm font-semibold text-white">Kirim Laporan</button>
		{/if}
	{/snippet}
</ModalDialog>
