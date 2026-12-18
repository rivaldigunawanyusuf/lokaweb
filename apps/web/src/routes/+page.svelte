<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import {
		ArrowRight,
		Check,
		ChevronDown,
		ExternalLink,
		MessageCircle,
		Monitor,
		Smartphone
	} from 'lucide-svelte';
	import type { PageData } from './$types';
	import LokaIcon from '$lib/components/ui/LokaIcon.svelte';
	import Navbar from '$lib/components/ui/Navbar.svelte';
	import Footer from '$lib/components/ui/Footer.svelte';
	import SiteRenderer from '$lib/components/renderer/SiteRenderer.svelte';
	import {
		SITE_PALETTES,
		catalogStyleLabel,
		resolveCatalogStyle,
		type LayoutId,
		type SiteRecord
	} from '$lib/types/site';
	import { formatRupiah } from '$lib/utils/format';
	import { animateShowcaseSwap, initLandingMotion } from '$lib/utils/landingMotion';
	import { SITE_HOST } from '$lib/utils/siteHost';

	let { data }: { data: PageData } = $props();

	let showcaseSites = $derived(data.showcaseSites ?? []);
	const layoutShowcaseOrder: LayoutId[] = [
		'boutique',
		'gallery',
		'pantry',
		'minimal',
		'export',
		'artisan',
		'culinary',
		'service',
		'editorial'
	];

	let distinctShowcaseSites = $derived.by<SiteRecord[]>(() => {
		const picked: SiteRecord[] = [];
		const usedLayouts = new Set<string>();
		const preferSlugs: Partial<Record<LayoutId, string>> = {
			boutique: 'senja-atelier',
			gallery: 'aroma-nusantara',
			pantry: 'karya-rasa-pantry',
			minimal: 'karsa-ceramics',
			export: 'rempah-maluku-jaya',
			artisan: 'tenun-timor-karya',
			culinary: 'dapur-kue-sari',
			service: 'kilau-shoe-care',
			editorial: 'kopi-gayo-nusantara'
		};

		for (const lid of layoutShowcaseOrder) {
			const preferredSlug = preferSlugs[lid];
			const match =
				(preferredSlug && showcaseSites.find((s) => s.slug === preferredSlug)) ||
				showcaseSites.find((s) => s.spec.design.layoutId === lid && !usedLayouts.has(lid));
			if (match && !picked.some((p) => p.id === match.id)) {
				picked.push(match);
				usedLayouts.add(match.spec.design.layoutId);
			}
		}

		for (const s of showcaseSites) {
			if (picked.length >= 9) break;
			if (!picked.some((p) => p.id === s.id)) picked.push(s);
		}
		return picked;
	});

	const heroPromptExamples = [
		{
			label: 'Parfum Atelier',
			text: 'Kami Aroma Nusantara Lab di Ubud. Jual parfum extrait 50ml 465rb dan lilin aroma kayu cendana 320rb.',
			triptychIdx: 0
		},
		{
			label: 'Kopi Gayo',
			text: 'Kami Kopi Gayo Nusantara di Takengon, Aceh. Jual kopi arabika Gayo 200g 78rb dan wine process 95rb.',
			triptychIdx: 1
		},
		{
			label: 'Pantry & Bumbu',
			text: 'Usaha Karya Rasa Pantry di Malang. Jual minyak bawang cabai asap 68rb dan madu hutan randu 115rb.',
			triptychIdx: 2
		}
	] as const;

	const industries = [
		{
			key: 'kuliner',
			label: 'Kuliner & Kue',
			desc: 'Menu rapi, keranjang pesan WhatsApp.',
			img: '/images/showcase/kue-basah.webp',
			alt: 'Aneka kue basah tradisional Indonesia'
		},
		{
			key: 'kopi',
			label: 'Kopi & Minuman',
			desc: 'Cerita asal biji dan paket langganan.',
			img: '/images/showcase/coffee-roastery.webp',
			alt: 'Kopi sangrai hangat dari roastery lokal'
		},
		{
			key: 'ekspor',
			label: 'Ekspor & B2B',
			desc: 'Katalog ID/EN lengkap MOQ, HS Code & RFQ.',
			img: '/images/showcase/spices-export.webp',
			alt: 'Rempah nusantara siap ekspor'
		},
		{
			key: 'fashion',
			label: 'Kriya & Fashion',
			desc: 'Lookbook 2 kolom atau galeri visual.',
			img: '/images/showcase/fashion-jacket-brown.webp',
			alt: 'Koleksi jaket suede dan lookbook fashion lokal'
		},
		{
			key: 'jasa',
			label: 'Jasa & Studio',
			desc: 'Daftar tarif jelas dan jadwal layanan.',
			img: '/images/showcase/shoe-care.webp',
			alt: 'Studio perawatan sepatu profesional'
		}
	];

	const workflowSteps = [
		{
			step: 'Langkah 1',
			icon: 'spark' as const,
			img: '/images/landing/step-1-cerita.webp',
			alt: 'Ilustrasi pemilik usaha memfoto produk roti dan kopi sambil menceritakan jualannya',
			title: 'Ceritakan usaha atau pilih desain',
			desc: 'Tulis nama usaha, kota, dan produk yang dijual dalam bahasa sehari-hari. Kategori dan zona waktu terdeteksi otomatis.'
		},
		{
			step: 'Langkah 2',
			icon: 'canvas' as const,
			img: '/images/landing/step-2-studio.webp',
			alt: 'Ilustrasi studio kanvas visual untuk mengedit kartu produk dan memilih palet warna',
			title: 'Edit langsung di kanvas visual',
			desc: 'Klik bagian mana pun di pratinjau untuk mengubah foto, harga, atau warna lewat pop-up sederhana, atau aktifkan Sidebar opsional.'
		},
		{
			step: 'Langkah 3',
			icon: 'globe-export' as const,
			img: '/images/landing/step-3-tayang.webp',
			alt: 'Ilustrasi paket siap kirim, daftar centang pesanan di ponsel, kartu QR meja, dan jangkauan ekspor',
			title: 'Tayangkan & bagikan tautan',
			desc: 'Aktifkan alamat websitemu (/s/nama-usahamu), cetak kartu QR meja ukuran A6, atau unduh file HTML mandiri.'
		}
	];

	const pricingTiers = [
		{
			name: 'Mulai Gratis',
			price: 'Rp0',
			period: 'selamanya',
			desc: 'Cocok untuk usaha yang baru merintis katalog online.',
			featured: false,
			cta: 'Coba Gratis Sekarang',
			href: '/mulai',
			perks: [
				'1 website aktif dengan alamat sendiri (/s/nama-usahamu)',
				'Katalog produk & keranjang pesan WhatsApp',
				'Kartu QR meja siap cetak ukuran A6',
				'Ekspor file HTML mandiri kapan saja'
			]
		},
		{
			name: 'UMKM Tumbuh',
			price: 'Rp49.000',
			period: 'per bulan',
			desc: 'Untuk toko yang ingin tampil makin rapi dan kelola pesanan masuk.',
			featured: true,
			cta: 'Mulai Uji Coba',
			href: '/mulai?mode=umkm_catalog',
			perks: [
				'Hingga 5 website usaha & cabang',
				'Kotak masuk pesanan & ekspor CSV rapi',
				'Bantuan penulisan deskripsi & FAQ otomatis',
				'Hingga 10 foto produk buatan AI per bulan'
			]
		},
		{
			name: 'Siap Ekspor',
			price: 'Rp99.000',
			period: 'per bulan',
			desc: 'Dirancang untuk pemasok B2B, kriya, dan produsen rempah.',
			featured: false,
			cta: 'Pilih Paket Ekspor',
			href: '/mulai?kategori=ekspor',
			perks: [
				'Mode dwibahasa Indonesia & Inggris (ID/EN)',
				'Tabel MOQ, HS Code & kapasitas produksi',
				'Formulir penawaran harga (RFQ) internasional',
				'Prioritas verifikasi lencana NIB, Halal & ISO'
			]
		}
	];

	const faqs = [
		{
			q: 'Apakah saya harus paham coding atau desain?',
			a: 'Sama sekali tidak. Kamu cukup menulis cerita singkat seperti mengirim chat WhatsApp atau memilih salah satu desain siap pakai. Semua tulisan, foto, dan warna masih bisa diubah dengan sekali klik di kanvas.'
		},
		{
			q: 'Bagaimana cara pembeli memesan dari website saya?',
			a: 'Pembeli memilih produk di katalog, menentukan jumlah, lalu menekan tombol pesan. LokaWeb menyusun ringkasan pesanan lengkap dengan total harga dan langsung membukanya ke nomor WhatsApp usahamu.'
		},
		{
			q: 'Apakah nomor WhatsApp dan data usaha saya aman?',
			a: 'Ya. Sebelum teks dikirim ke bantuan AI eksternal (bila aktif), nomor telepon dan email disamarkan otomatis. Lencana legalitas seperti Halal, P-IRT, atau NIB hanya tampil jika kamu mengisi nomornya sendiri.'
		},
		{
			q: 'Bisakah website dipakai di luar LokaWeb?',
			a: 'Bisa. Setelah tayang, kamu dapat mengunduh satu file HTML mandiri yang bersih dan bisa diunggah ke hosting mana pun tanpa terkunci di satu platform.'
		},
		{
			q: 'Apakah tersedia untuk usaha ekspor ke luar negeri?',
			a: 'Tersedia. Pilih kategori Ekspor & B2B agar website otomatis menampilkan tombol bahasa Inggris (EN), kolom MOQ dan HS Code, serta formulir permintaan penawaran harga (RFQ).'
		}
	];

	let heroStory = $state('');
	let heroCenterIdx = $state(1);
	let heroFocalEl: HTMLElement | undefined = $state();

	let selectedIdx = $state(0);
	let viewport = $state<'desktop' | 'mobile'>('desktop');

	let pageRootEl: HTMLElement | undefined = $state();
	let showcaseBodyEl: HTMLElement | undefined = $state();

	let heroTriptychSites = $derived.by<SiteRecord[]>(() => {
		const order = ['aroma-nusantara', 'kopi-gayo-nusantara', 'karya-rasa-pantry'];
		const picked: SiteRecord[] = [];
		for (const slug of order) {
			const found = showcaseSites.find((s) => s.slug === slug);
			if (found) picked.push(found);
		}
		if (picked.length < 3) {
			for (const s of distinctShowcaseSites) {
				if (picked.length >= 3) break;
				if (!picked.some((p) => p.id === s.id)) picked.push(s);
			}
		}
		return picked;
	});

	let heroCenterSite = $derived(heroTriptychSites[heroCenterIdx] ?? heroTriptychSites[0] ?? null);
	let heroLeftIdx = $derived(
		heroTriptychSites.length > 1
			? (heroCenterIdx + heroTriptychSites.length - 1) % heroTriptychSites.length
			: 0
	);
	let heroRightIdx = $derived(
		heroTriptychSites.length > 2 ? (heroCenterIdx + 1) % heroTriptychSites.length : 0
	);
	let heroLeftSite = $derived(heroTriptychSites.length > 1 ? heroTriptychSites[heroLeftIdx] ?? null : null);
	let heroRightSite = $derived(heroTriptychSites.length > 2 ? heroTriptychSites[heroRightIdx] ?? null : null);

	let activeSite = $derived(distinctShowcaseSites[selectedIdx] ?? distinctShowcaseSites[0] ?? null);

	function paletteFor(site: SiteRecord) {
		return SITE_PALETTES.find((p) => p.id === site.spec.design.paletteId) ?? SITE_PALETTES[0];
	}

	function headingFontFor(site: SiteRecord): string {
		if (site.spec.design.fontPairing === 'modern') return 'var(--font-dm)';
		if (site.spec.design.fontPairing === 'warm') return 'var(--font-fraunces)';
		return 'var(--font-serif)';
	}

	function focusHeroCard(idx: number) {
		heroCenterIdx = idx;
		void animateShowcaseSwap(heroFocalEl ?? null);
	}

	function pickHeroExample(ex: (typeof heroPromptExamples)[number]) {
		heroStory = ex.text;
		focusHeroCard(ex.triptychIdx);
	}

	function handleHeroSubmit(e: SubmitEvent) {
		e.preventDefault();
		const q = heroStory.trim();
		void goto(q ? `/mulai?story=${encodeURIComponent(q)}` : '/mulai');
	}

	function selectSite(idx: number) {
		selectedIdx = idx;
		void animateShowcaseSwap(showcaseBodyEl ?? null);
	}

	function setViewport(mode: 'desktop' | 'mobile') {
		viewport = mode;
		void animateShowcaseSwap(showcaseBodyEl ?? null);
	}

	onMount(() => {
		if (!pageRootEl) return;
		let destroyed = false;
		let cleanup: (() => void) | undefined;

		void initLandingMotion(pageRootEl).then((fn) => {
			if (destroyed) {
				fn();
			} else {
				cleanup = fn;
			}
		});

		return () => {
			destroyed = true;
			cleanup?.();
		};
	});
</script>

<svelte:head>
	<title>LokaWeb - Buat Website UMKM &amp; Ekspor Tanpa Ribet</title>
	<meta
		name="description"
		content="Builder website sederhana untuk UMKM, jasa lokal, dan eksportir Indonesia. Ceritakan usahamu, pilih desain, langsung jadi katalog WhatsApp dan RFQ siap pakai."
	/>
</svelte:head>

<div class="min-h-screen bg-canvas text-ink" bind:this={pageRootEl}>
	<div
		data-scroll-progress
		aria-hidden="true"
		class="pointer-events-none fixed inset-x-0 top-0 z-50 h-[2px] origin-left scale-x-0 bg-accent/85"
	></div>

	<Navbar />

	<main class="overflow-x-clip">
		<!-- Hero: Editorial Serif+Sans + Interactive Story Bar + Layered 3-Storefront Triptych -->
		<section class="border-b border-line bg-canvas">
			<div class="mx-auto max-w-6xl px-4 pt-10 pb-14 sm:px-6 sm:pt-12 lg:pt-14 lg:pb-20">
				<div class="mx-auto max-w-3xl text-center">
					<h1
						data-hero-stagger
						class="text-[2.35rem] font-medium leading-[1.06] tracking-[-0.035em] text-ink sm:text-[3.5rem] lg:text-[4rem]"
					>
						Ceritakan usahamu,<br />
						<span class="pr-1 font-serif font-normal italic text-accent-ink">website</span> langsung jadi
					</h1>
					<p
						data-hero-stagger
						class="mx-auto mt-4 max-w-xl text-[16px] leading-relaxed text-ink-secondary sm:text-[17px]"
					>
						Tulis jualanmu dalam beberapa kalimat atau pilih gaya toko. Katalog produk, pesan WhatsApp, dan profil ekspor ID/EN langsung siap tayang.
					</p>
				</div>

				<!-- Interactive 1-sentence Story Bar -->
				<div data-hero-stagger class="mx-auto mt-6 max-w-2xl">
					<form
						onsubmit={handleHeroSubmit}
						class="flex flex-col gap-2 rounded-2xl border border-control/45 bg-surface p-2 shadow-[var(--shadow-md)] transition-shadow focus-within:border-accent focus-within:ring-4 focus-within:ring-accent/12 sm:flex-row sm:items-center"
					>
						<label for="hero-story-input" class="sr-only">Ceritakan usahamu secara singkat</label>
						<input
							id="hero-story-input"
							name="heroStory"
							type="text"
							bind:value={heroStory}
							placeholder="Mis. Jual kopi Gayo mulai 78rb..."
							class="min-h-[46px] flex-1 bg-transparent px-3.5 text-[15px] text-ink placeholder:text-ink-muted focus:outline-none"
						/>
						<button
							type="submit"
							class="inline-flex min-h-[46px] shrink-0 items-center justify-center gap-2 rounded-xl bg-accent px-5 text-sm font-semibold text-white transition-colors hover:bg-accent-hover"
						>
							Buat Website
							<ArrowRight class="h-4 w-4" aria-hidden="true" />
						</button>
					</form>

					<div class="mt-3 flex flex-wrap items-center justify-center gap-x-2 gap-y-1.5 text-xs text-ink-muted">
						<span>Coba contoh:</span>
						{#each heroPromptExamples as ex (ex.label)}
							{@const active = heroCenterIdx === ex.triptychIdx}
							<button
								type="button"
								onclick={() => pickHeroExample(ex)}
								class="rounded-lg px-2.5 py-1 font-medium transition-colors {active
									? 'bg-tonal text-ink'
									: 'text-ink-secondary hover:bg-tonal/70 hover:text-ink'}"
							>
								{ex.label}
							</button>
						{/each}
						<span aria-hidden="true">·</span>
						<a href="#contoh" class="font-medium text-accent-ink hover:underline">Lihat 9 gaya situs</a>
					</div>
				</div>

				<!-- Layered 3-Storefront Editorial Triptych -->
				{#if heroTriptychSites.length > 0 && heroCenterSite}
					<div data-hero-card class="relative mx-auto mt-8 max-w-6xl sm:mt-10">
						<div class="relative flex items-center justify-center">
							<!-- Left Recessed Wing -->
							{#if heroLeftSite}
								{@const lp = paletteFor(heroLeftSite)}
								<div class="hidden w-[27%] shrink-0 -mr-10 lg:block">
									<button
										type="button"
										onclick={() => focusHeroCard(heroLeftIdx)}
										aria-label="Tampilkan contoh {heroLeftSite.spec.business.name}"
										style="background: {lp.bg}; color: {lp.ink}; border-color: {lp.border};"
										class="w-full origin-right -rotate-2 scale-[0.94] overflow-hidden rounded-2xl border text-left opacity-85 shadow-[var(--shadow-md)] transition-all duration-300 hover:scale-[0.97] hover:opacity-100"
									>
										<div
											class="flex items-center justify-between gap-2 border-b px-3.5 py-2.5"
											style="border-color: {lp.border};"
										>
											<span
												class="truncate text-xs font-semibold"
												style="font-family: {headingFontFor(heroLeftSite)};"
											>
												{heroLeftSite.spec.business.name}
											</span>
											<span class="shrink-0 text-[10px] opacity-75">
												{catalogStyleLabel(resolveCatalogStyle(heroLeftSite.spec.design))}
											</span>
										</div>
										<div class="aspect-[4/3] w-full overflow-hidden">
											<img
												src={heroLeftSite.spec.hero.imageUrl || '/images/showcase/parfum-hero.webp'}
												alt={heroLeftSite.spec.business.name}
												loading="lazy"
												class="h-full w-full object-cover"
											/>
										</div>
										<p class="truncate px-3.5 py-2.5 text-[11px] opacity-80">
											{heroLeftSite.spec.business.location.city} · {catalogStyleLabel(resolveCatalogStyle(heroLeftSite.spec.design))}
										</p>
									</button>
								</div>
							{/if}

							<!-- Center Focal Storefront -->
							{#if heroCenterSite}
								{@const cp = paletteFor(heroCenterSite)}
								{@const centerProducts = heroCenterSite.spec.products.filter((p) => !p.hidden).slice(0, 2)}
								<div class="relative z-20 w-full shrink-0 lg:w-[62%]">
									<div
										bind:this={heroFocalEl}
										style="background: {cp.bg}; color: {cp.ink}; border-color: {cp.border};"
										class="overflow-hidden rounded-3xl border shadow-[var(--shadow-lg)]"
									>
										<div
											class="flex items-center justify-between gap-3 border-b px-5 py-3"
											style="background: {cp.surface}; border-color: {cp.border};"
										>
											<div class="flex min-w-0 items-center gap-2">
												<span
													class="truncate text-sm font-semibold"
													style="font-family: {headingFontFor(heroCenterSite)};"
												>
													{heroCenterSite.spec.business.name}
												</span>
												<span
													class="hidden truncate text-xs sm:inline"
													style="color: {cp.inkMuted};"
												>
													· {heroCenterSite.spec.business.location.city}
												</span>
											</div>
											<a
												href="/s/{heroCenterSite.slug}"
												style="color: {cp.primary};"
												class="inline-flex shrink-0 items-center gap-1 text-xs font-semibold hover:underline"
											>
												Buka situs
												<ExternalLink class="h-3.5 w-3.5" aria-hidden="true" />
											</a>
										</div>

										<div class="grid grid-cols-1 sm:grid-cols-12">
											<div class="relative aspect-[16/10] overflow-hidden sm:col-span-6 sm:aspect-auto sm:min-h-[300px]">
												<img
													src={heroCenterSite.spec.hero.imageUrl || '/images/showcase/coffee-roastery.webp'}
													alt="Contoh website {heroCenterSite.spec.business.name}"
													fetchpriority="high"
													class="h-full w-full object-cover"
												/>
											</div>

											<div class="flex flex-col justify-between p-5 sm:col-span-6 sm:p-6">
												<div>
													<h2
														class="text-lg font-semibold leading-snug"
														style="font-family: {headingFontFor(heroCenterSite)};"
													>
														{heroCenterSite.spec.hero.headline}
													</h2>
													<p
														class="mt-1.5 line-clamp-2 text-xs leading-relaxed"
														style="color: {cp.inkMuted};"
													>
														{heroCenterSite.spec.business.tagline}
													</p>

													{#if centerProducts.length > 0}
														<div class="mt-4 space-y-2">
															{#each centerProducts as prod (prod.id)}
																<div
																	class="flex items-center gap-2.5 rounded-xl border p-2"
																	style="background: {cp.surface}; border-color: {cp.border};"
																>
																	<img
																		src={prod.imageUrl || heroCenterSite.spec.hero.imageUrl || '/images/showcase/coffee-roastery.webp'}
																		alt={prod.name}
																		class="h-10 w-10 shrink-0 rounded-lg object-cover"
																	/>
																	<div class="min-w-0 flex-1">
																		<p class="truncate text-xs font-medium">{prod.name}</p>
																		<p class="truncate text-[11px]" style="color: {cp.inkMuted};">
																			{prod.moq ? `MOQ ${prod.moq}` : prod.unit}
																		</p>
																	</div>
																	<span class="tabular-nums shrink-0 text-xs font-semibold">
																		{prod.price > 0 ? formatRupiah(prod.price) : 'RFQ'}
																	</span>
																</div>
															{/each}
														</div>
													{/if}
												</div>

												<div
													class="mt-4 flex items-center justify-between gap-2 border-t pt-3"
													style="border-color: {cp.border};"
												>
													<span class="truncate text-[11px] font-medium" style="color: {cp.inkMuted};">
														{catalogStyleLabel(resolveCatalogStyle(heroCenterSite.spec.design))}
													</span>
													<a
														href="/mulai?kategori={heroCenterSite.spec.business.category}&layout={heroCenterSite.spec.design.layoutId}{heroCenterSite.templateId ? `&desain=${heroCenterSite.templateId}` : ''}"
														style="background: {cp.primary}; color: {cp.primaryInk};"
														class="inline-flex min-h-[34px] shrink-0 items-center gap-1 rounded-xl px-3.5 text-xs font-semibold transition-opacity hover:opacity-90"
													>
														Pakai gaya ini
														<ArrowRight class="h-3.5 w-3.5" aria-hidden="true" />
													</a>
												</div>
											</div>
										</div>
									</div>
								</div>
							{/if}

							<!-- Right Recessed Wing -->
							{#if heroRightSite}
								{@const rp = paletteFor(heroRightSite)}
								<div class="hidden w-[27%] shrink-0 -ml-10 lg:block">
									<button
										type="button"
										onclick={() => focusHeroCard(heroRightIdx)}
										aria-label="Tampilkan contoh {heroRightSite.spec.business.name}"
										style="background: {rp.bg}; color: {rp.ink}; border-color: {rp.border};"
										class="w-full origin-left rotate-2 scale-[0.94] overflow-hidden rounded-2xl border text-left opacity-85 shadow-[var(--shadow-md)] transition-all duration-300 hover:scale-[0.97] hover:opacity-100"
									>
										<div
											class="flex items-center justify-between gap-2 border-b px-3.5 py-2.5"
											style="border-color: {rp.border};"
										>
											<span
												class="truncate text-xs font-semibold"
												style="font-family: {headingFontFor(heroRightSite)};"
											>
												{heroRightSite.spec.business.name}
											</span>
											<span class="shrink-0 text-[10px] opacity-75">
												{catalogStyleLabel(resolveCatalogStyle(heroRightSite.spec.design))}
											</span>
										</div>
										<div class="aspect-[4/3] w-full overflow-hidden">
											<img
												src={heroRightSite.spec.hero.imageUrl || '/images/showcase/pantry-hero.webp'}
												alt={heroRightSite.spec.business.name}
												loading="lazy"
												class="h-full w-full object-cover"
											/>
										</div>
										<p class="truncate px-3.5 py-2.5 text-[11px] opacity-80">
											{heroRightSite.spec.business.location.city} · {catalogStyleLabel(resolveCatalogStyle(heroRightSite.spec.design))}
										</p>
									</button>
								</div>
							{/if}
						</div>

						<!-- Mobile & tablet 3-storefront switcher -->
						<div class="mt-4 flex flex-wrap items-center justify-center gap-1.5 lg:hidden">
							{#each heroTriptychSites as tSite, idx (tSite.id)}
								{@const active = heroCenterIdx === idx}
								<button
									type="button"
									onclick={() => focusHeroCard(idx)}
									aria-pressed={active}
									class="min-h-[36px] rounded-xl px-3 text-xs transition-colors {active
										? 'border border-line bg-surface font-semibold text-ink shadow-[var(--shadow-xs)]'
										: 'font-medium text-ink-secondary hover:text-ink'}"
								>
									{tSite.spec.business.name.split(' ').slice(0, 2).join(' ')}
								</button>
							{/each}
						</div>
					</div>
				{/if}
			</div>
		</section>

		<!-- Industry Photo Cards -->
		<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-24">
			<div data-reveal-heading class="flex flex-col items-start justify-between gap-4 sm:flex-row sm:items-end">
				<div>
					<h2 class="text-2xl font-medium tracking-[-0.025em] text-ink sm:text-[2rem]">
						Usaha apa yang kamu jalankan?
					</h2>
					<p class="mt-2 max-w-xl text-[15px] text-ink-secondary">
						Pilih bidang usahamu agar kami langsung menyiapkan contoh foto, katalog, dan tombol yang paling pas.
					</p>
				</div>
				<a href="/desain" class="inline-flex items-center gap-1.5 text-sm font-medium text-accent-ink hover:underline">
					Semua desain
					<ArrowRight class="h-4 w-4" aria-hidden="true" />
				</a>
			</div>

			<div data-reveal-grid class="mt-8 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-5">
				{#each industries as ind (ind.key)}
					<a
						data-reveal-item
						href="/mulai?kategori={ind.key}"
						class="group overflow-hidden rounded-2xl border border-line bg-surface transition-[border-color,box-shadow] duration-200 hover:border-control hover:shadow-[var(--shadow-xs)]"
					>
						<div class="aspect-[4/3] overflow-hidden bg-tonal">
							<img
								src={ind.img}
								alt={ind.alt}
								loading="lazy"
								class="h-full w-full object-cover"
							/>
						</div>
						<div class="p-4">
							<p class="text-[15px] font-medium text-ink">{ind.label}</p>
							<p class="mt-1 text-xs leading-relaxed text-ink-secondary">{ind.desc}</p>
						</div>
					</a>
				{/each}
			</div>
		</section>

		<!-- Interactive 9-Layout Showcase with Flush Sidebar -->
		{#if distinctShowcaseSites.length > 0 && activeSite}
			<section id="contoh" class="scroll-mt-20 border-y border-line bg-surface py-16 sm:py-24">
				<div class="mx-auto max-w-6xl px-4 sm:px-6">
					<div data-reveal-heading class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
						<div>
							<h2 class="text-2xl font-medium tracking-[-0.025em] text-ink sm:text-[2rem]">
								Satu platform, 9 gaya website berbeda
							</h2>
							<p class="mt-2 max-w-xl text-[15px] text-ink-secondary">
								Setiap gaya memiliki tampilan dan katalog berbeda. Pilih contoh usaha untuk melihat hasil aslinya.
							</p>
						</div>

						<div class="flex items-center gap-3">
							<div class="hidden rounded-xl border border-line bg-tonal p-1 lg:inline-flex">
								<button
									type="button"
									onclick={() => setViewport('desktop')}
									aria-pressed={viewport === 'desktop'}
									class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium transition-colors {viewport === 'desktop'
										? 'bg-surface text-ink shadow-[var(--shadow-xs)]'
										: 'text-ink-muted hover:text-ink'}"
								>
									<Monitor class="h-3.5 w-3.5" aria-hidden="true" />Desktop
								</button>
								<button
									type="button"
									onclick={() => setViewport('mobile')}
									aria-pressed={viewport === 'mobile'}
									class="inline-flex min-h-[34px] items-center gap-1.5 rounded-lg px-3 text-xs font-medium transition-colors {viewport === 'mobile'
										? 'bg-surface text-ink shadow-[var(--shadow-xs)]'
										: 'text-ink-muted hover:text-ink'}"
								>
									<Smartphone class="h-3.5 w-3.5" aria-hidden="true" />Ponsel
								</button>
							</div>

							<a
								href="/desain"
								class="hidden items-center gap-1 text-sm font-medium text-accent-ink hover:underline sm:inline-flex"
							>
								Semua desain
								<ArrowRight class="h-3.5 w-3.5" aria-hidden="true" />
							</a>
						</div>
					</div>

					<div
						data-reveal-panel
						class="mt-8 rounded-3xl border border-line bg-tonal p-2.5 sm:p-3.5"
					>
						<!-- Mobile & tablet horizontal template switcher -->
						<div class="landing-scroll-strip mb-2.5 flex items-center gap-1.5 overflow-x-auto pb-0.5 lg:hidden">
							{#each distinctShowcaseSites as site, idx (site.id)}
								{@const active = selectedIdx === idx}
								<button
									type="button"
									onclick={() => selectSite(idx)}
									aria-pressed={active}
									class="flex shrink-0 items-center gap-2 rounded-2xl px-2.5 py-2 text-left transition-colors {active
										? 'border border-line/90 bg-surface text-ink shadow-[var(--shadow-xs)]'
										: 'border border-transparent text-ink-secondary hover:bg-surface/70 hover:text-ink'}"
								>
									<img
										src={site.spec.hero.imageUrl || '/images/showcase/coffee-roastery.webp'}
										alt={site.spec.business.name}
										loading="lazy"
										class="h-8 w-8 shrink-0 rounded-lg bg-tonal object-cover"
									/>
									<span class="whitespace-nowrap">
										<span class="block text-xs {active ? 'font-semibold text-ink' : 'font-medium'}">
											{site.spec.business.name}
										</span>
										<span class="block text-[11px] text-ink-muted">
											{catalogStyleLabel(resolveCatalogStyle(site.spec.design))}
										</span>
									</span>
								</button>
							{/each}
						</div>

						<!-- Desktop flush sidebar + live preview split -->
						<div class="grid grid-cols-1 gap-3 lg:grid-cols-[276px_minmax(0,1fr)] lg:items-stretch xl:grid-cols-[292px_minmax(0,1fr)]">
							<aside
								aria-label="Pilih contoh website"
								class="hidden rounded-2xl border border-line bg-surface p-2 lg:flex lg:flex-col"
							>
								<div class="flex flex-1 flex-col justify-between gap-0.5">
									{#each distinctShowcaseSites as site, idx (site.id)}
										{@const active = selectedIdx === idx}
										<button
											type="button"
											onclick={() => selectSite(idx)}
											aria-pressed={active}
											class="flex w-full items-center gap-2.5 rounded-xl px-2.5 py-2 text-left transition-colors {active
												? 'bg-tonal text-ink shadow-[var(--shadow-xs)]'
												: 'text-ink-secondary hover:bg-tonal/60 hover:text-ink'}"
										>
											<img
												src={site.spec.hero.imageUrl || '/images/showcase/coffee-roastery.webp'}
												alt={site.spec.business.name}
												loading="lazy"
												class="h-9 w-9 shrink-0 rounded-lg bg-tonal object-cover"
											/>
											<span class="min-w-0 flex-1">
												<span class="block truncate text-[13px] leading-tight {active ? 'font-semibold text-ink' : 'font-medium'}">
													{site.spec.business.name}
												</span>
												<span class="mt-0.5 block truncate text-[11px] leading-tight text-ink-muted">
													{catalogStyleLabel(resolveCatalogStyle(site.spec.design))}
												</span>
											</span>
											{#if active}
												<span aria-hidden="true" class="h-1.5 w-1.5 shrink-0 rounded-full bg-accent"></span>
											{/if}
										</button>
									{/each}
								</div>

								<div class="mt-2 border-t border-line pt-2">
									<a
										href="/mulai?kategori={activeSite.spec.business.category}&layout={activeSite.spec.design.layoutId}&katalog={resolveCatalogStyle(activeSite.spec.design)}{activeSite.templateId ? `&desain=${activeSite.templateId}` : ''}"
										class="inline-flex min-h-[40px] w-full items-center justify-center gap-1.5 rounded-xl bg-accent px-4 text-xs font-semibold text-white transition-colors hover:bg-accent-hover"
									>
										Pakai Gaya Ini
										<ArrowRight class="h-3.5 w-3.5" aria-hidden="true" />
									</a>
								</div>
							</aside>

							<!-- Live preview card -->
							<div class="flex min-w-0 flex-col overflow-hidden rounded-2xl border border-line bg-surface">
								<div class="flex h-12 shrink-0 items-center justify-between gap-3 border-b border-line bg-canvas/70 px-4">
									<span class="min-w-0 truncate text-xs text-ink-muted">
										{SITE_HOST}/s/{activeSite.slug}<span class="hidden sm:inline"> · {activeSite.spec.business.location.city}</span>
									</span>

									<a
										href="/s/{activeSite.slug}"
										class="inline-flex min-h-[36px] shrink-0 items-center gap-1 whitespace-nowrap text-xs font-medium text-accent-ink hover:underline"
									>
										<span class="sm:hidden">Buka</span>
										<span class="hidden sm:inline">Buka penuh</span>
										<ExternalLink class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
									</a>
								</div>

								<div class="flex flex-1 justify-center overflow-hidden bg-tonal/45">
									<div
										bind:this={showcaseBodyEl}
										class="h-[500px] w-full overflow-y-auto bg-white transition-[max-width] duration-300 ease-out lg:h-[526px] {viewport === 'mobile'
											? 'max-w-[390px] border-x border-line shadow-[var(--shadow-sm)]'
											: ''}"
									>
										<SiteRenderer
											spec={activeSite.spec}
											mode="showcase"
											slug={activeSite.slug}
										/>
									</div>
								</div>
							</div>
						</div>

						<!-- Mobile & tablet CTA below preview -->
						<div class="mt-2.5 lg:hidden">
							<a
								href="/mulai?kategori={activeSite.spec.business.category}&layout={activeSite.spec.design.layoutId}&katalog={resolveCatalogStyle(activeSite.spec.design)}{activeSite.templateId ? `&desain=${activeSite.templateId}` : ''}"
								class="inline-flex min-h-[44px] w-full items-center justify-center gap-1.5 rounded-xl bg-accent px-5 text-xs font-semibold text-white transition-colors hover:bg-accent-hover"
							>
								Pakai Gaya Ini
								<ArrowRight class="h-3.5 w-3.5" aria-hidden="true" />
							</a>
						</div>
					</div>
				</div>
			</section>
		{/if}

		<!-- Before & After WhatsApp Proof -->
		<section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-24">
			<div data-reveal-heading class="mx-auto max-w-2xl text-center">
				<h2 class="text-2xl font-medium tracking-[-0.025em] text-ink sm:text-[2rem]">
					Bandingkan cara lama dan cara rapi
				</h2>
				<p class="mt-2 text-[15px] text-ink-secondary">
					Pelanggan lebih cepat yakin belanja saat harga, foto, dan jam buka tertata dalam satu tautan.
				</p>
			</div>

			<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-2 md:items-stretch">
				<div data-reveal-item class="flex h-full flex-col rounded-3xl border border-line bg-tonal p-6 sm:p-8">
					<p class="text-xs font-medium text-ink-muted">Sebelum pakai LokaWeb</p>
					<h3 class="mt-2 text-lg font-medium text-ink">Chat menumpuk dan berulang</h3>
					<ul class="mt-5 grid flex-1 grid-cols-1 gap-3 text-[15px] text-ink-secondary md:grid-rows-3">
						<li class="flex items-center gap-3 rounded-2xl border border-line bg-surface px-4 py-3.5 text-sm leading-relaxed shadow-[var(--shadow-xs)]">
							<MessageCircle class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
							<span>"Kak, daftar harga dan menu lengkapnya ada di mana?"</span>
						</li>
						<li class="flex items-center gap-3 rounded-2xl border border-line bg-surface px-4 py-3.5 text-sm leading-relaxed shadow-[var(--shadow-xs)]">
							<MessageCircle class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
							<span>"Masih buka jam segini kak? Alamat pastinya sebelah mana?"</span>
						</li>
						<li class="flex items-center gap-3 rounded-2xl border border-line bg-surface px-4 py-3.5 text-sm leading-relaxed shadow-[var(--shadow-xs)]">
							<MessageCircle class="h-4 w-4 shrink-0 text-ink-muted" aria-hidden="true" />
							<span>"Bisa kirim brosur bahasa Inggris dan MOQ untuk ekspor?"</span>
						</li>
					</ul>
				</div>

				<div data-reveal-item class="flex h-full flex-col rounded-3xl border border-accent/30 bg-accent-tint/55 p-6 sm:p-8">
					<p class="text-xs font-medium text-accent-ink">Sesudah pakai LokaWeb</p>
					<h3 class="mt-2 text-lg font-medium text-ink">Satu tautan menjawab semuanya</h3>
					<ul class="mt-5 grid flex-1 grid-cols-1 gap-3 text-[15px] text-ink md:grid-rows-3">
						<li class="flex items-center gap-3 rounded-2xl border border-line bg-surface px-4 py-3.5 text-sm leading-relaxed shadow-[var(--shadow-xs)]">
							<Check class="h-4 w-4 shrink-0 text-success" aria-hidden="true" />
							<span>Foto, harga, dan pilihan satuan tampil rapi di ponsel maupun laptop.</span>
						</li>
						<li class="flex items-center gap-3 rounded-2xl border border-line bg-surface px-4 py-3.5 text-sm leading-relaxed shadow-[var(--shadow-xs)]">
							<Check class="h-4 w-4 shrink-0 text-success" aria-hidden="true" />
							<span>Jam buka lokal, alamat peta, dan rincian pesanan WhatsApp otomatis siap pakai.</span>
						</li>
						<li class="flex items-center gap-3 rounded-2xl border border-line bg-surface px-4 py-3.5 text-sm leading-relaxed shadow-[var(--shadow-xs)]">
							<Check class="h-4 w-4 shrink-0 text-success" aria-hidden="true" />
							<span>Situs ekspor dilengkapi tombol EN dan formulir penawaran resmi (RFQ).</span>
						</li>
					</ul>
				</div>
			</div>
		</section>

		<!-- 3 Simple Steps with Meta AI Editorial Illustrations -->
		<section id="cara-kerja" class="scroll-mt-20 border-y border-line bg-surface py-16 sm:py-24">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div data-reveal-heading class="max-w-2xl">
					<h2 class="text-2xl font-medium tracking-[-0.025em] text-ink sm:text-[2rem]">
						Tiga langkah sederhana sampai tayang
					</h2>
					<p class="mt-2 text-[15px] text-ink-secondary">
						Tidak perlu menunggu berhari-hari atau membayar mahal jasa pembuatan web.
					</p>
				</div>

				<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-3">
					{#each workflowSteps as item (item.step)}
						<div
							data-reveal-item
							class="flex flex-col overflow-hidden rounded-3xl border border-line bg-canvas transition-[border-color,box-shadow] duration-200 hover:border-control hover:shadow-[var(--shadow-xs)]"
						>
							<div class="landing-illus-frame aspect-[16/10] w-full overflow-hidden border-b border-line bg-tonal">
								<img
									data-illus-img
									src={item.img}
									alt={item.alt}
									width="960"
									height="600"
									loading="lazy"
									class="h-full w-full object-cover"
								/>
							</div>
							<div class="flex flex-1 flex-col p-6">
								<div class="flex items-center justify-between">
									<span class="text-xs font-medium text-ink-muted">{item.step}</span>
									<LokaIcon name={item.icon} class="h-5 w-5 text-accent-ink" />
								</div>
								<h3 class="mt-3 text-lg font-medium text-ink">{item.title}</h3>
								<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">{item.desc}</p>
							</div>
						</div>
					{/each}
				</div>
			</div>
		</section>

		<!-- Sub-Tema 2 / SDG 8 Impact Section with Flagship Illustration -->
		<section id="dampak" class="scroll-mt-20 bg-canvas py-16 sm:py-24">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div class="grid grid-cols-1 items-center gap-8 lg:grid-cols-12 lg:gap-10">
					<div data-reveal-heading class="lg:col-span-6">
						<p class="text-xs font-medium text-accent-ink">
							Sub-Tema 2: Economy &amp; Digital Empowerment (SDG 8)
						</p>
						<h2 class="mt-2 text-2xl font-medium tracking-[-0.025em] text-ink sm:text-[2rem]">
							Dampak nyata untuk usaha lokal Indonesia
						</h2>
						<p class="mt-3 text-[15px] leading-relaxed text-ink-secondary">
							Dirancang untuk menjawab tiga kebutuhan utama digitalisasi UMKM: menjangkau pelanggan lokal hingga luar negeri, merapikan pencatatan pesanan, serta menjaga kemudahan pakai dari kota mana pun.
						</p>
					</div>

					<div data-reveal-panel class="lg:col-span-6">
						<div class="landing-illus-frame overflow-hidden rounded-3xl border border-line bg-tonal shadow-[var(--shadow-sm)]">
							<div class="aspect-[16/10] overflow-hidden">
								<img
									data-illus-img
									src="/images/landing/sdg8-empowerment.webp"
									alt="Ilustrasi pelaku usaha sangrai kopi, pembuat roti, dan perajin tenun Indonesia terhubung ke pasar digital dan ekspor"
									width="1200"
									height="750"
									loading="lazy"
									class="h-full w-full object-cover"
								/>
							</div>
						</div>
					</div>
				</div>

				<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 md:grid-cols-3">
					<div
						data-reveal-item
						class="rounded-3xl border border-line bg-surface p-6 transition-[border-color,box-shadow] duration-200 hover:border-control hover:shadow-[var(--shadow-xs)]"
					>
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-accent-tint text-accent-ink">
							<LokaIcon name="globe-export" class="h-5 w-5" />
						</span>
						<h3 class="mt-4 text-lg font-medium text-ink">Memperluas akses pasar</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Etalase publik ringan yang siap ditempel di Instagram, Google Maps, kartu QR meja A6, maupun dikirim ke buyer ekspor dalam bahasa Inggris.
						</p>
					</div>

					<div
						data-reveal-item
						class="rounded-3xl border border-line bg-surface p-6 transition-[border-color,box-shadow] duration-200 hover:border-control hover:shadow-[var(--shadow-xs)]"
					>
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-success-bg text-success">
							<LokaIcon name="whatsapp" class="h-5 w-5" />
						</span>
						<h3 class="mt-4 text-lg font-medium text-ink">Meningkatkan efisiensi operasional</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Keranjang otomatis menyusun rincian pesanan ke WhatsApp dan menampung permintaan penawaran B2B (RFQ) rapi di satu kotak masuk.
						</p>
					</div>

					<div
						data-reveal-item
						class="rounded-3xl border border-line bg-surface p-6 transition-[border-color,box-shadow] duration-200 hover:border-control hover:shadow-[var(--shadow-xs)]"
					>
						<span class="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-tonal text-ink">
							<LokaIcon name="storefront" class="h-5 w-5" />
						</span>
						<h3 class="mt-4 text-lg font-medium text-ink">Mendorong pertumbuhan ekonomi lokal yang inklusif</h3>
						<p class="mt-2 text-[15px] leading-relaxed text-ink-secondary">
							Tanpa coding, ringan untuk jaringan luar Jawa, dan otomatis mengikuti zona waktu lokal WIB, WITA, serta WIT.
						</p>
					</div>
				</div>
			</div>
		</section>

		<!-- Pricing Tiers -->
		<section id="harga" class="scroll-mt-20 border-t border-line bg-tonal/60 py-16 sm:py-24">
			<div class="mx-auto max-w-6xl px-4 sm:px-6">
				<div data-reveal-heading class="mx-auto max-w-2xl text-center">
					<h2 class="text-2xl font-medium tracking-[-0.025em] text-ink sm:text-[2rem]">
						Biaya jelas dan terjangkau
					</h2>
					<p class="mt-2 text-[15px] text-ink-secondary">
						Mulai gratis hari ini. Seluruh fitur aktif penuh tanpa biaya selama masa uji coba dan penjurian; skema di bawah adalah model keberlanjutan bisnis jangka panjang.
					</p>
				</div>

				<div data-reveal-grid class="mt-10 grid grid-cols-1 gap-6 lg:grid-cols-3">
					{#each pricingTiers as tier (tier.name)}
						<div
							data-reveal-item
							class="flex flex-col rounded-3xl border p-6 sm:p-7 {tier.featured
								? 'border-accent bg-surface shadow-[var(--shadow-sm)]'
								: 'border-line bg-surface'}"
						>
							<div class="flex items-center justify-between gap-2">
								<h3 class="text-lg font-medium text-ink">{tier.name}</h3>
								{#if tier.featured}
									<span class="rounded-full bg-accent-tint px-3 py-1 text-xs font-medium text-accent-ink">Paling Diminati</span>
								{/if}
							</div>
							<p class="mt-2 text-sm text-ink-secondary">{tier.desc}</p>
							<div class="mt-5 flex items-baseline gap-1.5">
								<span class="tabular-nums text-3xl font-medium text-ink">{tier.price}</span>
								<span class="text-sm text-ink-muted">/ {tier.period}</span>
							</div>
							<ul class="mt-6 flex-1 space-y-3 text-sm text-ink-secondary">
								{#each tier.perks as perk}
									<li class="flex items-start gap-2.5">
										<Check class="mt-0.5 h-4 w-4 shrink-0 text-success" aria-hidden="true" />
										<span>{perk}</span>
									</li>
								{/each}
							</ul>
							<a
								href={tier.href}
								class="mt-7 inline-flex min-h-[48px] w-full items-center justify-center rounded-xl text-sm font-semibold transition-colors {tier.featured
									? 'bg-accent text-white hover:bg-accent-hover'
									: 'border border-control bg-surface text-ink hover:bg-tonal'}"
							>
								{tier.cta}
							</a>
						</div>
					{/each}
				</div>
				<p class="mt-6 text-center text-xs text-ink-muted">
					<LokaIcon name="shield" class="mr-1 inline h-4 w-4 text-success" />
					Pada prototipe lomba ini seluruh fitur dapat dicoba gratis tanpa tagihan nyata.
				</p>
			</div>
		</section>

		<!-- Plain-language FAQ -->
		<section class="mx-auto max-w-3xl px-4 py-16 sm:px-6 sm:py-24">
			<h2
				data-reveal-heading
				class="text-center text-2xl font-medium tracking-[-0.025em] text-ink sm:text-[2rem]"
			>
				Pertanyaan yang sering ditanyakan
			</h2>
			<div data-reveal-grid class="mt-8 space-y-3">
				{#each faqs as f (f.q)}
					<details data-reveal-item class="group rounded-2xl border border-line bg-surface px-5 py-4">
						<summary class="flex cursor-pointer list-none items-center justify-between gap-4 text-[15px] font-medium text-ink">
							<span>{f.q}</span>
							<ChevronDown class="h-4 w-4 shrink-0 text-ink-muted transition-transform group-open:rotate-180" aria-hidden="true" />
						</summary>
						<p class="mt-3 text-[15px] leading-relaxed text-ink-secondary">{f.a}</p>
					</details>
				{/each}
			</div>
		</section>

		<!-- Warm Closing CTA -->
		<section class="border-t border-line bg-surface py-16 sm:py-24">
			<div class="mx-auto max-w-4xl px-4 sm:px-6">
				<div
					data-reveal-panel
					class="rounded-3xl border border-line bg-tonal/70 px-6 py-12 text-center shadow-[var(--shadow-xs)] sm:px-12 sm:py-14"
				>
					<h2 class="text-balance text-2xl font-medium tracking-[-0.025em] text-ink sm:text-4xl">
						Siap punya website rapi untuk usahamu hari ini?
					</h2>
					<p class="mx-auto mt-3 max-w-xl text-[16px] text-ink-secondary">
						Mulai dari satu paragraf cerita tentang produkmu. Ubah kapan saja langsung dari ponsel atau laptop.
					</p>
					<div class="mt-7 flex flex-wrap justify-center gap-3">
						<a
							href="/mulai"
							class="inline-flex min-h-[48px] items-center gap-2 rounded-xl bg-accent px-7 text-[15px] font-semibold text-white shadow-[var(--shadow-xs)] transition-colors hover:bg-accent-hover"
						>
							Buat Website Gratis
							<ArrowRight class="h-4 w-4" aria-hidden="true" />
						</a>
						<a
							href="/masuk"
							class="inline-flex min-h-[48px] items-center rounded-xl border border-control bg-surface px-6 text-[15px] font-medium text-ink transition-colors hover:bg-canvas"
						>
							Coba Akun Demo UMKM
						</a>
					</div>
				</div>
			</div>
		</section>
	</main>

	<Footer />
</div>
