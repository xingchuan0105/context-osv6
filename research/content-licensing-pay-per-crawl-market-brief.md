# Findings Brief: Content Licensing / Pay-Per-Crawl / Attribution Infrastructure Market

Researched: 2026-09-06. Sources: live web search (English + Chinese), URLs inline. Confidence tags: [reported] = multiple credible outlets or primary source; [single-source] = one outlet only; [self-reported] = vendor's own claim; [unverified] = weak/low-authority source, treat as directional.

---

## 1. Pay-per-crawl / bot-metering infrastructure

### Cloudflare Pay Per Crawl
- **Status**: Launched as private beta with "Content Independence Day" July 2025; still private beta as of Dec 2025; per one secondary tracker, HTTP-402 broadened June 18, 2026, with "1 billion+ HTTP 402 responses/day" fired across the network [single-source, B]. https://techinformed.com/cloudflare-buys-human-native-to-build-licensed-ai-data-marketplace/ , https://sqmagazine.co.uk/cloudflare-statistics/
- **Mechanism**: HTTP 402 + HTTP Message Signatures (RFC 9421); publisher sets per-request price (floor ~$0.01, observed $0.01-$0.25); Cloudflare is merchant of record. Only for Cloudflare-fronted sites. https://webscraft.org/blog/paypercrawl-vid-cloudflare-u-20252026-chi-varto-prodavati-sviy-kontent-iibotam?lang=en
- **Adoption**: >1M domains on AI Crawl Control; 2.5M sites fully disallow AI training as of Aug 2025; 416B AI bot requests blocked since Jul 1 2025 (Prince, WIRED event). Early adopters: AP, Adweek, Fortune, Conde Nast, TIME; Stack Overflow joint case study Feb 19 2026 [existence reported; claimed effect "~32% less unauthorized bot traffic, ~27% more licensing revenue" is single-source/NA-authority]. https://www.coronium.io/blog/closing-web-ai-crawler-blocking-pay-per-crawl-2026
- **Real publisher revenue**: No verified payout figures published. Practitioner estimate (C-authority): large sites $50-200k/mo optimistic, or $800-2,500/mo for a 15M-pageview site; medium $50-500/mo; small blogs $0-50/mo; "90-95% of sites earn <$100/month." Estimated Cloudflare cut ~30% (interview-based, Columbia Journalism Lab report). https://www.niemanlab.org/2026/05/the-emerging-ai-content-licensing-market-puts-news-publishers-in-a-double-bind-a-new-report-warns/
- **Strategic moves**: Acquired Human Native AI (Jan 2026, terms undisclosed); from Sept 15 2026 new/free sites default-block AI training crawls. Cloudflare Q1 2026 revenue $639.8M (+34% YoY) - Pay Per Crawl immaterial to revenue today; an option bet. https://entrepreneurloop.com/cloudflare-human-native-acquisition-ai-data-marketplace/ , https://www.fobi.com/cloud-edge/companies/cloudflare

### TollBit
- **Funding**: $24M Series A led by Lightspeed (company blog; also Section 32, Jeff Dean, Manuel Bronstein); third-party tracker cites $31M+ total [Series A self-reported primary; total NA-authority]. https://tollbit.com/blog/series-a/ , https://www.extruct.ai/hub/tollbit-com-funding/
- **Publisher count**: ~7,000 publisher sites (mid-2026, Digiday citing CEO Toshit Panigrahi); earlier 2,000-3,000 (Sept 2025 Akamai release). https://digiday.com/media/the-washington-posts-arc-xp-adds-tollbit-to-help-publishers-make-money-from-ai-bot-traffic/ , https://www.akamai.com/newsroom/press-release/no-free-crawls-akamai-tollbit-and-skyfire-turn-traffic-into-revenue
- **Pricing mechanics**: Publisher sets per-access price (fixed or dynamic/keyword-based); bots authenticated via JWT, content served as markdown; TollBit handles metering/billing/settlement, takes 15-25% commission [vendor/competitor-sourced]. Also MCP-server deployment for agent-accessible endpoints. https://www.switchtools.io/tool/tollbit , https://www.xpay.sh/publishers/compare/xpay-vs-tollbit/
- **Payout data**: Only ~20% of ~7,000 sites have earned anything; "hundreds of dollars to tens of thousands per month" (CEO to Digiday, Apr 2026). Arc XP (WaPo CMS, 2,000+ sites) integration adds distribution. Recommended floor: 100k+ monthly pageviews.
- **Market context**: TollBit "State of the Bots" Q4 2025: 1 AI bot visit per 31 human pageviews; +29% QoQ [self-reported]. https://www.switchtools.io/hi/tool/tollbit

### ProRata.ai
- **Model**: Licensed-content-only answer engine (Gist) + embeddable Gist Answers + Gist Ads; patent-pending attribution engine scores each source's contribution per answer, splits revenue pro-rata. 50/50 revenue share with publishers (vs Perplexity's reported ~25% cap). https://pressgazette.co.uk/publishers/digital-journalism/prorata-publishers-ai-start-up-news-widget-answers/
- **Traction**: $40M Series B (Touring Capital, Sept 2025); total raised $75M+; $25M Series A at ~$130M post (Aug 2024). 750+ publishers signed (The Atlantic, Guardian, TIME, Vox, BuzzFeed, Sports Illustrated). BUT: estimated ~$3M annualized ad revenue on ~100k monthly visits mid-2025 [analyst estimate, single-source]. First publisher payouts expected Q3 2025 - no public payout-scale confirmation found. https://www.ctol.digital/news/prorata-ai-secures-500-publisher-deals-transform-ai-search-economics/ , https://www.builtinla.com/articles/prorata-raises-40m-series-b-20250905

### Others in the metering layer
- **ScalePost**: founded 2024 by ex-Fast Company CEO Ahmed Malik; analytics free, ~15% cut of licensing revenue; powers Perplexity's Publishers Program infra (TIME, Der Spiegel, Fortune, Texas Tribune, WordPress.com). https://static1.squarespace.com/static/5efcb64b1cf16e4c487b2f61/t/68d597b6be811a4e0417f32e/1758828470174/CJL+Brief_AI+Licensing+Market_ONA25.pdf
- **Dappier**: $2M seed (Silverton, Jun 2024). Publishers expose content as RAG APIs (RSS ingestion), set per-query prices CPM-style; "no public adoption figure found" per DataLicenses.org tracker. Pivoted toward on-site AI search + "agentic ads". https://techcrunch.com/2024/06/26/dappier-is-building-a-marketplace-for-publishers-to-sell-their-content-to-llm-builders/ , https://datalicenses.org/initiatives/dappier/
- **Sphere**: pay-per-use RAG marketplace with "DataVal" pricing engine; adoption confidential per CJL brief.
- **Akamai + TollBit + Skyfire** (Sept 2025): edge-enforced redirect of AI bots to paywalls; ~450M quarterly bots redirected [self-reported]. https://www.akamai.com/newsroom/press-release/no-free-crawls-akamai-tollbit-and-skyfire-turn-traffic-into-revenue
- **RSL (Really Simple Licensing)**: open standard for machine-readable license/price terms; Yahoo, Quora, Medium, Reddit, O'Reilly, Fastly, Raptive signed (Sept 2025). https://view.inews.qq.com/a/20250912A03IBG00
- **Big Tech marketplaces**: Microsoft Publisher Content Marketplace (PCM, Feb 2026; pilot partners AP, Conde Nast, Hearst, Vox, USA Today, Business Insider, People Inc; "bring-your-own-license"; fees undisclosed). Amazon reportedly planning an AWS-adjacent content marketplace (The Information, Feb 2026 - unconfirmed). https://about.ads.microsoft.com/en/blog/post/february-2026/building-toward-a-sustainable-content-economy-for-the-agentic-web , https://www.publishersweekly.com/pw/by-topic/digital/content-and-e-books/article/99670-microsoft-amazon-plan-ai-content-marketplaces.html

### OpenAI "Preferred Publisher Program"
- Leaked deck (Adweek, May 2024): two-tier comp = guaranteed licensing value + variable value tied to engagement/display success; members get priority placement and richer link treatment in ChatGPT. Deals are bilateral, not open rate card. https://www.adweek.com/media/openai-preferred-publisher-program-deck/

---

## 2. Publisher-AI licensing deals (market evidence)

Reported headline numbers (most unconfirmed by parties):

| Deal | Value | Notes |
|---|---|---|
| OpenAI-News Corp (May 2024) | up to $250M/5yr (~$50M/yr) | WSJ-reported |
| Meta-News Corp (Mar 2026) | up to $50M/yr x 3yr ($150M) | WSJ-reported |
| Google-Reddit (Feb 2024) | ~$60M/yr | widely reported |
| OpenAI-Reddit | ~$70M/yr reported; Reddit disclosed $203M aggregate contract value in IPO filing | SEC-documented aggregate |
| Amazon-NYT (May 2025) | $20-25M/yr reported | |
| OpenAI-Dotdash Meredith | >=$16M/yr | confirmed in IAC filings/earnings call |
| OpenAI-FT (Apr 2024) | $5-10M/yr reported | |
| OpenAI-Axel Springer (Dec 2023) | ~$13M/yr x 3yr; other reports $25-30M total or "tens of millions of euros" - inconsistent, treat as range | |
| Shutterstock AI licensing | $104M revenue in 2023 across OpenAI/Meta/Google/Amazon/Apple | company-disclosed |
| Wiley-undisclosed AI co. | $23M one-time; authors not notified/paid | earnings-call confirmed |
| Taylor & Francis-Microsoft | ~$10M (~GBP 8M) first year | |
| HarperCollins | $5,000/title opt-in nonfiction | |
| Perplexity Publishers Program | reported $42.5M revenue-share pool; ~25% share cap | unconfirmed |
| Anthropic authors settlement (Bartz) | $1.5B, ~500k titles, ~$3,000/title, 50/50 author/publisher split; final approval ~Jul 2026 | court documents |
| Meta-Reuters (Oct 2024); Microsoft-Informa ($10M+); Mistral-AFP (grounding only, explicitly NOT training) | various | |

https://llmpulse.ai/blog/ai-content-licensing-deals/ , https://everything-pr.com/ai-licensing-tracker , https://authorsguild.org/advocacy/artificial-intelligence/what-authors-need-to-know-about-the-anthropic-settlement/ , https://writerbeware.blog/2026/07/23/anthropic-settlement-update-final-settlement-approved/

**Pattern - who gets paid:**
- Fixed-fee deals go almost exclusively to large publishers/platforms with legal leverage (News Corp, Reddit, NYT, Springer, Wiley). Early OpenAI pitches to smaller publishers reportedly $1-5M/yr. https://llmpulse.ai/blog/openai-publisher-deals/
- **Creators behind the content usually get nothing**: Reddit users' rights signed away via ToS; Wiley/T&F authors not notified or paid; Anthropic settlement pays authors ~$1,500/title after publisher 50% split. https://www.nicheof.one/p/a-manifesto-for-solo-operators-who
- **Long-tail mechanisms that exist**: TollBit (~7k sites, 20% earning), ProRata ("NYT or local paper in Buffalo" both eligible), Microsoft PCM ("publishers of all sizes"), UK CLA collective Generative AI Training Licence (Q3 2025; covers training + fine-tuning + RAG; PLS 4,500 publishers, ALCS 125k writers), News/Media Alliance x Bria collective RAG licensing for small/mid publishers (50/50 split on attributed usage, Mar 2026). https://nquiringminds.com/ai-legal-news/uk-copyright-licensing-agency-to-launch-generative-ai-training-licence-in-2025/ , https://digiday.com/media/news-media-alliance-signs-ai-licensing-deal-to-unlock-recurring-rag-revenue-for-small-and-mid-sized-publishers/
- Reality check: Digiday (Feb 2026) - marketplaces risk being "supply-heavy experiments" without buy-side demand. https://digiday.com/media/the-case-for-and-against-publisher-content-marketplaces/

---

## 3. RAG-specific licensing (retrieval != training)

- **The market is bifurcating explicitly**: Mistral-AFP is real-time grounding only, "explicitly not for training"; Reuters/AP block training bots but allow paid search/RAG bots; copyright.sh meta-tag spec separates prices for infer/embed/tune/train stages. https://blog.copyright.sh/2025/11/25/the-price-discovery-problem-why-ai-content-markets-are-broken-and-how-to-fix-them/
- **TollBit bot paywall vs RAG license**: TollBit's per-access pay-per-scrape (markdown delivery) is the RAG/inference lane; it also "manages larger licensing agreements including some made outside TollBit" (CJL brief). Competitors frame TollBit as "licensing model rather than real-time per-query micropayments" [competitor source, self-serving]. https://www.xpay.sh/publishers/compare/xpay-vs-tollbit/
- **Per-query price discovery is real but young**: enterprise RAG per-response budgets estimated $0.10-$1.00, split across 3-10 sources -> per-retrieval ceiling ~$0.10; emerging per-1k-token ranges: floor $0.001-0.01 (UGC), standard $0.02-0.08 (blogs), premium $0.10-0.25 (journalism), ultra-premium $0.50-2.00 (research/proprietary) [single blog, NA authority - directional]. Key tension: price above the buyer's per-query threshold -> filtered out entirely.
- **Dappier** is the clearest "small publisher sets per-query RAG price" platform (RSS -> RAG API -> marketplace, publisher-set pricing), but no public adoption/payout figures. https://datalicenses.org/initiatives/dappier/
- **Structural critique** (ONA/CJL + Nieman reports): pricing only the retrieval layer while foundation models got training data free "structurally undervalues" publishers; middlemen take big cuts (ScalePost ~15%, Cloudflare est. ~30%); RAG is where recurring revenue and publisher leverage sit. https://www.niemanlab.org/2026/05/the-emerging-ai-content-licensing-market-puts-news-publishers-in-a-double-bind-a-new-report-warns/

---

## 4. Attribution / per-citation payment economics

- **Working products**: ProRata (per-use attribution scoring -> 50/50 pro-rata split of ad/sub revenue); Bria x News/Media Alliance (attribution model determines publisher share, 50/50); Perplexity (rev share when cited, via ScalePost infra, $42.5M pool reported); Perplexity Comet Plus ($5/mo add-on; Conde Nast, CNN, Fortune, LA Times, WaPo). https://agentpaytrend.com/wordpress-micropayments-3-scenarios-2028/
- **Payment rails maturing underneath**: x402 (Coinbase; 165M+ txns, 69k active agents as of Apr 2026, Coinbase figures [self-reported]), Stripe ACP (live in ChatGPT Sept 2025), Google AP2 (spec v0.2 Apr 2026), Skyfire/KYAPay, Nevermined ($0.001/txn MCP paywalls, 1.38M txns self-reported), Visa/Mastercard/PayPal agentic products. https://github.com/trevormil/bolt/blob/main/research/agent-networks/02-economic-layer.md
- **Sam Altman publicly backed micropayment-per-use models** (May 2026 podcast), signaling OpenAI may move beyond lump-sum licensing. https://www.niemanlab.org/2026/05/sam-altman-backs-micropayment-model-for-ai-agents-to-compensate-publishers/
- **Status verdict**: per-citation micropayment exists only as (a) pooled revenue share with attribution-based splitting (ProRata/Bria/Perplexity), and (b) protocol plumbing (x402 et al.) with no mainstream content product on top. No failure post-mortems found, but ProRata's ~$3M annualized revenue vs $75M raised shows thin demand. Historical caution: human-reader micropayments failed in 2003 (Shirky mental-transaction-cost); the 2026 thesis is that AI agents remove that friction.

---

## 5. Marketplace-cut precedent (metered third-party data/knowledge, rev-share, small-supplier payouts)

- **Apify Store**: closest working analog. 80% revenue share to actor developers (20% commission); pricing models rental / pay-per-result / pay-per-event; "$500K+ monthly payouts" claimed [via MCPize, a competitor - self-serving but specific]; hidden deduction: platform compute costs (example $70 revenue -> $49 payout, effective ~70%). https://mcpize.com/alternatives/apify
- **RapidAPI**: tiered commission 30%->15% (keep 70-85%); anecdotal cases: email-validation API to $3k/mo in 6 months; AI text API to $8k/mo in 12 months [blog case studies, NA authority - unverifiable]. https://www.erconsulting.tech/blog/make-money-with-apis-rapidapi-apify-2026
- **Datarade/Monda**: lead-gen, not metered payouts - 500+ providers, 100k+ business users/mo, $5M+ qualified data budgets via RFXs monthly; Datarade itself ~$2.1M ARR bootstrapped (getlatka, C authority). No supplier payout figures. https://www.datacommercecloud.com/channel-integrations/datarade-marketplace , https://getlatka.com/companies/datarade
- **AWS Data Exchange**: no public supplier-earnings data found; data-marketplace platform market projected $3.5B by 2028 (2022 report). https://finance.yahoo.com/news/global-data-marketplace-platform-market-124600672.html
- **AI-training-data intermediaries with real payouts**: Troveo AI distributed $5M+ to video creators ($1-4/min unused footage; buyers Google, OpenAI, Moonvalley) [TechHQ, NA authority]; Human Native AI (rev-share/subscription deals, takes a cut) acquired by Cloudflare Jan 2026; ElevenLabs Music Marketplace (licensed Kobalt/Merlin training data; payout rates undisclosed). https://techhq.com/2025/01/content-creators-strike-gold-in-ai-content-licensing-boom/ , https://techcrunch.com/2024/06/08/deal-dive-human-native-ai-is-building-the-marketplace-for-ai-training-licensing-deals/
- **Verdict**: working marketplace-cut models exist and pay small suppliers - but the proven ones (Apify, RapidAPI) sell developer tooling/API access, not knowledge content to agents. Knowledge-content marketplaces (Dappier, TollBit, Human Native, Trainspot) are all pre-scale on payout evidence.

---

## 6. China parallels

- **No pay-per-crawl infrastructure equivalent found.** China's model is corpus/data licensing, not bot metering.
- **视觉中国 (VCG, 000681.SZ)**: clearest "VCG-style licensing for the AI era" case - >700M licensed multimodal items, ~800k contributors, ~300 partner orgs; AI training-data clients incl. Alibaba, Microsoft, Tencent, Huawei, Jianying, Kuaishou, MiniMax; 2025 value-added services revenue (incl. AI data licensing) RMB 45.542M = 5.9% of total revenue - real but small; first-ever revenue distribution to upstream contributors from LLM training-data licensing completed H1 2025; filed for HK IPO June 2026. https://k.sina.com.cn/article_8290426953_1ee25e0490010182je.html , https://www.jiemian.com/article/13826989.html
- **Chinese content platforms & AI crawling**: Xiaohongshu - first Chinese AI training-data copyright case (4 illustrators v. Trik AI, filed 2023, pending as of mid-2025; XHS claims user-agreement license); anecdote (podcast, B authority) that Baidu paid for Xiaohongshu data; Zhihu progressively closed to crawling (anti-bot verification), data value said to have declined as AI-written content flooded in. No public evidence of Zhihu/WeChat-MP/XHS operating systematic paid AI-access programs; WeChat MP content is hard to crawl and highly valued (podcast claims OpenAI holds more MP data than Chinese labs) [unverified]. https://ipc.court.gov.cn/zh-cn/news/view-4513.html , https://www.xiaoyuzhoufm.com/episode/664b329c251bd96e6c90e3f2
- **Media collective action**: April 2026 - seven major Chinese financial media jointly declared a ban on AI training use of their content; expected playbook "statement -> negotiation (pay-per-token / revenue share / data-for-equity / tiered licensing) -> litigation" vs Baidu/Alibaba/Tencent/ByteDance [Huxiu, A authority]. https://www.huxiu.com/article/4855233.html
- **Regulatory infrastructure**: Interim Measures for Generative AI Services require lawfully-sourced training data; Nov 2025 national standard requires licenses/contracts for open-source, self-collected, and commercial corpora; May 2026 - 22 institutions launched a "national-level licensed high-quality corpus" in Shenzhen under "license first, use later" with blockchain provenance (scale/pricing undisclosed). https://news.mydrivers.com/1/1147/1147146.htm
- **Data exchanges**: Shanghai Data Exchange opened a corpus section July 2023 (30 products -> 60+ products/10TB+ by Sept 2023; 1,500+ data products overall; RMB 4B+ total exchange turnover 2024); partners incl. CNKI, Haitian Ruisheng, TRS. https://www.chinadep.com/bulletin/news/CTC_20230915141724640633 , https://www.gzw.sh.gov.cn/shgzw_zxzx_gqdt/20241225/9edc2f39876e4f74895dbbab20171e48.html
- **Listed corpus plays**: ChineseAll (中文在线, 5M+ content items), Tongfang CNKI, 中国科传, Haitian Ruisheng (annotation; clients Microsoft/Tencent); IDC: China AI basic-data-services market RMB 6.262B in 2025 (+27.8% YoY), RMB 7.834B projected 2026. But Cailianshe (Aug 2026): "direct corpus-licensing revenue has not yet scaled"; domestic practice is "data localization + private deployment"; per-usage metering disputed - "whoever holds the metering data holds pricing power." https://m.cls.cn/detail/2467223 , https://xueqiu.com/4519875491/322243110
- **Other litigation**: iQIYI v. MiniMax (Hailuo AI) over video training data - pending, potentially landmark. https://www.junhe.com/legal-updates/2610

---

## Bottom line for the "intermediate knowledge workers' content" thesis

1. **Rails exist and are real, but revenue concentrates at the top**: lump-sum deals pay only big publishers; metering infra (Cloudflare/TollBit) pays ~20% of enrolled sites, mostly hundreds-to-thousands/month.
2. **No working per-citation micropayment product for individuals** - attribution-based pooled revenue share (ProRata 50/50, Bria/NMA 50/50) is the live design pattern; true per-query/per-citation settlement is protocol-stage (x402 et al.).
3. **The proven marketplace-cut analog (Apify 80/20, ~$500K/mo payouts) is developer tooling, not knowledge content** - the demand side (agents with budgets) is the missing half everywhere.
4. **China has no pay-per-crawl lane**; the lane is licensed corpora via data exchanges and stock-library players (VCG), plus collective media action. Regulation (GB standard, Interim Measures) makes licensed-data provenance a compliance requirement - potentially a stronger forcing function than the US litigation-driven path.
5. **Flagged unverifiable claims**: Cloudflare 1B 402s/day and Stack Overflow case-study effects (single/NA sources); TollBit commission 15-25% (vendor/competitor-sourced); Perplexity $42.5M pool (reported, unconfirmed); ProRata ~$3M revenue (analyst estimate); RapidAPI/Apify case-study earnings (blog anecdotes).
