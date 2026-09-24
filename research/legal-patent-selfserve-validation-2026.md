# Prosumer/Self-Serve Validation: Legal & Patent/Trademark Retrieval
Research date: 2026 (sources 2019–2026). Enterprise legal AI (Harvey etc.) and government-data plays excluded per scope.

## 1. China legal self-serve

### Prices (verified where possible)
- 法信 (Supreme Court-backed): 个人账号版 ¥1,980/人/年 on faxin.cn (checked 2026-08). Older price card: ¥2,380/yr (优享价 ¥2,020), ¥600/mo. Corpus: 4,200万 裁判大数据 + proprietary 司法文件/释义/观点/图书. Claims 190万+ registered users (registered ≠ paying; no paying-user or revenue figure found — UNVERIFIABLE). https://www.faxin.cn/
- 北大法宝: no public personal list price. Proxy evidence: 1898元/年「青年律师套餐」(3 databases, 2021 promo, marketed at young/solo lawyers); 法宝律爱多个人版 ¥1,500/yr (2025 bundle w/ 法宝学堂); institutional 法律信息总库 ¥117,000/yr (西南大学 procurement, 2025); Taobao gray-market shared accounts ¥150/half-year, ¥240/yr (3000+ 付款 listings) — strong signal of real individual demand + price sensitivity. https://www.so
hu.com/a/904176608_121123754 , https://www.taobao.com/list/product/北大法宝批量个人.htm
- 元典 (华宇): 元典智库 free tier; 标准版 ¥199/人/年; 法官怎么判 VIP ¥399/年; 元典律师工作平台 个人版 Pro ¥2,998/年 (legalmind.cn, current). http://legalmind.cn/lawyer/html/price.html
- 小包公·法律AI: 个人端 单次咨询 ¥6.9, 合同审查 ¥19.9, 30天会员 ¥399; 企业端 ¥9,900–89,000/年. (Single smzdm review source — UNVERIFIED primary.) Also ran a free ¥7,000-value gov-partnered promo in Guangzhou 天河 (2026-05).
- 通义法睿 (Alibaba): 体验版 free (法律研究 10次/月); 基础版(个人/微型企业) ¥100/月, 200次/月; API: 法律咨询 ¥0.7/次, 案例检索 ¥0.8/次, 法规检索 ¥0.3/次, 合同审查 ¥4/页. So: NOT free beyond trial, but very cheap at the个人 tier. https://help.aliyun.com/zh/model-studio/billing-for-tongyi-farui-1
- 得理法搜 (中科院背景): VIP ¥58/mo 连续包月 / ¥488/yr; SVIP ¥88/mo / ¥788/yr; 企业版 ¥1,498/yr. Claims 1.3亿 裁判文书 corpus. https://www.delilegal.com/
- 无讼: case-search portal still exists but "更新较慢" per 青年律师工作手册 3.0; no current pricing found — UNVERIFIED, likely fading.
- MetaLaw/秘塔: paid; one review claims ¥1,980/月 — UNVERIFIED/suspicious.

### Who pays & volume evidence
Paying individuals = solo/young lawyers (北大法宝 markets ¥1,898/yr directly at 青年律师; 律协 historically subsidized accounts, e.g. 大连律协 ¥90/yr/2009), 法务, 法学生/法考生 (法宝学堂 bundles). No vendor discloses paying-user counts or revenue. 法信's 190万 is registered users over 9 years. Gray-market account reselling on Taobao (¥20–25/mo equivalent, thousands of transactions) is the strongest volume signal — and shows willingness-to-pay is far below list price.

### Free chatbots eating the low end
Yes. Multiple 2025–2026 practitioner pieces: basic 咨询/代书 "在AI面前没有竞争力" (豆包/DeepSeek free); lawyers themselves say simple Q&A is dead; but chatbots hallucinate (fabricated lawyer names, wrong 管辖/时效 rules — documented 2026-08 网易/法诉宝 piece), so professional retrieval with real case grounding remains the paid wedge. 通义法睿 free tier + 豆包 compress the bottom of the market hard.

### 裁判文书网 status 2024–2026 (critical for data legality)
- New-upload collapse: 2020: 23.37M (最高法 official count 19.2M) → 2021: 16.8M/14.9M → 2022: 9.4M/10.4M → 2023: 5.7–6.2M → 2024 H1 only 1.31M; 公开率 81.3% (2020) → 12.5% (2023). After public outcry + 最高法 Jan 2024 "加大上网力度", 2024 rebounded to 9.69M new docs (+92.73% YoY). Total corpus ~1.52亿篇 as of Jan 2025. Sources: 中国法学网 (CASS, 2025-12), 人民日报/中国经济周刊 (2024-01), 财新 (2023-12), CCTV (2024-02).
- Jan 2024: 全国法院裁判文书库 launched — court-internal-only full database; the external site is now a subset.
- Access restrictions: mandatory phone-number login (since 2020-09), captchas, page-flip limits, no "公开时间" filter (deliberately, to block incremental crawlers), dynamic tokens, behavior fingerprinting, IP rate limits. Anti-crawler is aggressive and actively maintained.
- Legal risk for commercial re-publishers: real but bounded. Case law is split: (2019)苏05民终4745号 (苏州中院) — initial republication of public judgments not infringement (profit ≠ 非法利益), BUT failure to delete a person's info on request = 个人信息权益侵权 (deletion-on-request duty); 北京四中院 (梁雅冰案) — conditional re-use OK, judicial data shouldn't be monopolized; (2021)粤0303民初22078号 — 企查查 republishing judgments = legal business conduct; BUT (2022)京04民终311号 — 天眼查 liable for 名誉权 over inaccurate 被执行 info; (2017)赣0924民初1217号 — liable for stale 失信 data. Practical rule: republishing is tolerated IF accurate, updated, and deletion requests honored (PIPL). For a solo dev the bigger problem is acquisition: the official site is deliberately un-crawlable, and incumbents' 1.3–1.5亿-case archives predate the clampdown.

## 2. Overseas legal self-serve

### The proof-of-market event
Casetext ran $65/mo (Basic) and $99/mo (Premium) self-serve, month-to-month, popular with solos; CoCounsel Core $400/mo self-serve. Thomson Reuters bought it for $650M (2023) and RETIRED the standalone product 2025-04-01. Successor: Westlaw Advantage + CoCounsel Essentials ≈ $639/user/mo for a solo via TR's new self-serve configurator (1-yr term) — a 5–6x price jump. The vacated $25–150/mo prosumer tier is now contested by a wave of self-serve AI-native tools. https://www.vaquill.ai/blog/casetext-vs-westlaw-pricing-2026

### Current self-serve prices (all published/self-serve unless noted)
- Descrybe.ai: free base search over 3.6M+ AI-summarized opinions (built on Harvard CAP + CourtListener); paid Toolkit $10/mo personal / $20/mo commercial (2025 launch); now Legal Engine $25/mo, full Platform $50/mo. No contracts. https://descrybe.com/pricing
- Midpage: $25/mo (student), $99/mo (professional) + metered AI. https://midpage.ai/pricing
- Paxton AI: $499/user/mo or $2,999/yr, published, 7-day trial (older 2025 material shows $159/mo professional annual — price moved UP). Users: solos call it "game-changer"; recurring gripe = price. https://www.paxton.ai/pricing
- Spellbook: quote-only; reported $99–199/user/mo entry, $199–350 enterprise; median verified real contract $25,470/yr (CostBench, 6 buyer transactions); 7-day trial. Solo-reachable but sales-flavored.
- LawDroid Copilot: from $19/user/mo (ABA). LegesGPT: from $19.99/mo. TheLawGPT: free tier, $19.99/mo starter. Vaquill AI: sub-$100 self-serve suite.
- Fastcase (vLex, now Clio-owned via $1B acquisition 2025-11): FREE via 40+ state bars (~1.1M lawyers); standalone ~$65/mo.
- Westlaw/Lexis solo entry: ~$96–175/mo (2019 LawSites baseline, dated); with AI layer clears ~$400/seat — both quote-based, annual contracts, auto-renewal complaints.

### Does free (CourtListener/Free Law Project, Google Scholar) kill paid?
No — it kills the *data-access* moat, not the product. CourtListener: 10M+ opinions, RECAP archive (tens of millions of PACER docs, crowdsourced, ~30k extension users, ~100k new docket entries/day), free API (5,000 req/hr unauthenticated), bulk dumps, even a hosted MCP server. Descrybe is a 2-person company built entirely on this free corpus. What people still pay for: citator/treatment (KeyCite/Shepard's still unmatched; AI citators are "good enough" wedge), AI summarization/verification workflow, and 50-state statutes in one place. Free chatbots are distrusted for filings: Stanford/Yale 2024 benchmark — Lexis+ AI ~17% hallucination, Westlaw AI ~33%; general chatbots worse; courts sanction fabricated cites. Grounding + verification is the paid layer's reason to exist.

## 3. Patent/trademark self-serve

### Free baseline (strong)
Google Patents (120M+ docs, free), Espacenet (EPO, 120M+, free, CPC classification, but only 25-result download/page), USPTO Patent Public Search + new Trademark search (free), WIPO PatentScope/TMview (free), PQAI (free core, plain-English prior-art search; paid from $20/mo, PQAI+ chat $49/mo, API $199–700/mo). Lens.org: free for academic; as of 2026 commercial individual use requires ~$1,000/yr agreement (ownership moved Cambia → The Lens Limited/SPIE, 2026-06). Patent raw data is genuinely open: EPO OPS API, USPTO bulk, Google Patents Public Datasets (BigQuery).

### Paid prosumer/pro tier
- incoPat (Clarivate-owned): official online order page — ¥2,300/周, ¥5,500/月, ¥34,200/年 专业版; procurement records: 旗舰版 ¥40,000/yr, 研发版 ¥4,400/并发/yr. Updates 4x/week. ### Paid prosumer/pro tier
- incoPat (Clarivate-owned): official online order page — ¥2,300/周, ¥5,500/月, ¥34,200/年 专业版; procurement records: 旗舰版 ¥40,000/yr, 研发版 ¥4,400/并发/yr. Updates 4x/week. https://www.incopat.com/product/introduce
- 智慧芽 PatSnap: no public price (sales-led). Third-party: 基础版 ~¥1,500/月, 专业版 ~¥3,980/年 (tieba, UNVERIFIED); ¥380/年 personal (2022 zhidao, stale/UNVERIFIED); Taobao shared accounts ¥0.10 (3000+ 付款) — gray market proves demand + price sensitivity. 基础版 exports capped 5,000 patents/day.
- 佰腾网: cheap entry — 查专利 ¥168/年 (500 detail-views/yr/category), 年费监控 ¥21起 — closest thing to a true个人 micro-price in CN patent search. https://www.baiten.cn/product/patsearch
- Trademarkia: free search as funnel for filing ($499–699/class + $350 govt fee; watch subscription $59/mo; mixed reviews re upsells). TrademarkEngine $49–539 + $199/qtr monitoring (subscription-trap complaints). US DIY filers pay per-transaction, not subscriptions.
- Who pays: indie inventors mostly DON'T (free tools suffice for novelty checks; Ask Patents consensus); paying users = SME R&D/IP departments, patent agents (incoPat/智慧芽 ¥4k–40k/yr), and cross-border sellers (below).

### Standout segment: China cross-border sellers buying IP-infringement screening
Real, growing, paid:
- 睿观 AI (eric-bot; parent 三态股份, SZSE-listed; ~200-person team; Amazon SPN-certified): claims 超十万用户 / 近100,000家跨境企业 (company PR claim — UNVERIFIED independently). Point-based micro-payment: 200 free points (3-day trial); 外观/发明专利检测 10 pts/次, 版权/文本商标 1 pt/次; promo packs ¥16.8 (体验) and ¥618 (深度护航); enterprise API 千元级. Coverage: 2亿专利 + 1亿商标 + 6,000万版权 + 千万级 TRO 案例, daily updates, image-similarity (以图搜图) for design patents, listing-link scanning, TRO tagging, 智能改图. https://eric-bot.com/
- Competitors: 悟空火眼守卫 (2,000 free credits; ~10 free personal checks), 卓境 (1.8亿专利, 280万 TRO, 3 free checks, 3-min report), 知篱 (image design-patent check + listing scan + 7×24 monitoring; free-10 promo), 亚易智能, 卖家精灵 brand-word plugin, 领星ERP built-in 外观专利检索 (12 countries), 数字酋长 ERP 选品模块 ¥999/年 (~¥5/query, 中美欧 patent DBs).
- WTP anchor: one TRO/侵权 complaint = 和解金 ¥3万–30万 (or $500–5,000), account suspension, frozen funds. Sellers pay ¥500–1,000/yr or per-check micro-fees against that risk. Distribution via ERP integrations (店小秘/赛狐/领星) and seller communities — enterable by a solo dev.
- 2026-03: 睿观 shipped a compliance "Skill" for AI agents (OpenClaw/飞书Aily/Claude Code etc.) — segment already moving to API/agent delivery.

## 4. Freshness/structure vs AI quality
- Value = data freshness + structure FIRST, AI retrieval second. incoPat's paid differentiators are 法律状态/审查文件/同族/引证 + 4x/week updates, not chat; 睿观's are daily-updated DBs + TRO tags + image matching; 裁判文书网's officially acknowledged failures are 检索不便利/标准不统一/权威度不够.
- Incumbent search-quality complaints are documented: Westlaw AI ~33% hallucination / Lexis+ AI ~17% (Stanford/Yale, arxiv.org/html/2405.20362v1); practitioners treat Fastcase/Scholar as "good enough" for ~70% of solo research and resent Westlaw/Lexis lock-in and per-doc surprise charges; patent practitioners note Google Patents misses recent docs and has weak fielded search (Ask Patents), Lens beats it on families/citations.
- Implication for a RAG-strong dev: the wedge is NOT "better LLM answers" — it is fresh structured corpus + verification (citator/legal-status/TRO flags) + workflow packaging (image search, listing scan, alerting). AI quality is table stakes; the data pipeline is the moat.

## 5. Verdict & ranking

### Overseas legal self-serve (US)
(a) Real & paying: YES — strongest proof in dataset. Casetext's $65–99/mo solo tier → $650M exit; its retirement vacated the tier; Descrybe ($10–50/mo), Midpage ($25–99/mo), Paxton ($499/mo), LawDroid ($19/mo), LegesGPT ($20/mo) all self-serve with published prices/trials; ABA actively recommends them to solos.
(b) Accessible to solo dev: YES — CourtListener bulk/API + Harvard CAP + eCFR are free and legal; Descrybe proves a 2-person team can ship on them. Barriers: US-market distribution/trust, 50-state statutes coverage, citator expectations.
(c) Defensible vs free chatbots: MODERATE — grounding/verification is a real, court-sanction-backed differentiator; but the sub-$100 tier got crowded in 2025–26 and bar-bundled free Fastcase caps WTP.

### China legal self-serve
(a) Real & paying: PARTIAL — paying individuals exist (¥199–2,998/yr tiers sell; Taobao gray market shows volume), but no vendor discloses paying counts, and 青年律师 are price-sensitive (real WTP looks like ¥200–2,000/yr).
(b) Accessible to solo dev: NO/HARD — 裁判文书网 deliberately un-crawlable (login+captcha+tokens), new uploads collapsed 60–90% from peak, internal-only 全国法院裁判文书库 holds the full corpus, and re-publication carries PIPL deletion duties + 名誉权/个人信息 case-law risk. A fresh 1.5亿-case archive is not legally/scalably obtainable today.
(c) Defensible vs free chatbots: WEAK — 豆包/DeepSeek/通义法睿 free tiers absorb 咨询/代书 from below; 北大法宝/法信/威科 own authoritative corpora above. Worst squeeze position of the three.

### Patent/trademark self-serve
(a) Real & paying: YES with nuance — indie-inventor novelty search mostly free-rides (Google Patents/Espacenet/PQAI-free), don't target them. Paying prosumers = SME R&D/patent agents (incoPat ¥34k/yr, 智慧芽 ~¥4k/yr, 佰腾 ¥168/yr) and especially cross-border sellers, where micro-payment and ¥500–1,000/yr tools demonstrably sell.
(b) Accessible to solo dev: YES — patent/TM data is open and bulk-downloadable (EPO OPS, USPTO, WIPO, Google Patents Public Datasets); no PIPL-style republication trap; hard parts are engineering (外观专利 image similarity, daily legal-status updates, TRO tracking) — suits a strong-retrieval solo dev.
(c) Defensible vs free chatbots: GOOD — deliverable is a risk verdict against a live structured corpus (专利号/法律状态/TRO 标签/平台政策), not prose; chatbots can't do image-based design-patent matching or daily-monitored legal status; buyer's alternative is a ¥3万+ 和解金, so price anchoring is excellent.

### Ranking (Chinese solo dev with strong RAG)
1. **Cross-border seller IP-compliance (patent+trademark screening for 亚马逊/Temu sellers)** — paying proven, data open/legal, Chinese-native customer + distribution via seller ERPs/communities, moat = freshness + image/TRO structure, risk-anchored pricing. Clear #1.
2. **US legal research self-serve ($10–100/mo AI-native, CourtListener-based)** — paying proven, data free/legal; crowded 2026 field + hard US go-to-market from China; viable as API/engine play (Descrybe $25/mo Legal Engine is the template).
3. **China legal self-serve** — thinnest paying layer, free-chatbot + free-法睿 compression below, state-backed incumbents above, core corpus access-restricted and legally encumbered. Avoid as primary bet.
