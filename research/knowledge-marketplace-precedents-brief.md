# Sellable Knowledge Products: Marketplace/Transaction-Model Precedents — Findings Brief

Research window: 2015–2026, English + Chinese sources. Compiled for a Chinese solo developer evaluating a two-sided "publish knowledge → platform hosts + AI retrieval → consumers/agents pay → platform takes a cut" model.

Legend: **[UNVERIFIED]** = single low-authority source or self-reported; treat as directional only.

---

## 1. Knowledge-product platforms: what creators ACTUALLY sell, and the cut

### 得到 (Dedao / 思维造物) — sells *courses + identity*, not queryable knowledge
- Revenue 2019–2021: ¥6.28亿 / 6.75亿 / 8.43亿; net profit ¥1.15亿 / 0.40亿 / 1.25亿. Online knowledge services ≈ 64–67% of revenue (courses, 听书, ebooks). Source: IPO prospectus reporting. [界面](https://www.jiemian.com/article/7887496.html), [雪球](https://xueqiu.com/4649754500/227018780)
- **Demand is decaying**: new paying users fell 91.1万 → 82.61万 → 59.09万 (2019→2021); MAU fell from ~250万 (2017) to ~150万; DAU only 63.24万 against 4900万 registered users (2021). Course GMV stagnated/declined: ¥3.5亿 (2017) → 3.7亿 (2018) → 3.4亿 (2019). [投中网](https://www.chinaventure.com.cn/news/78-20220808-370459.html), [36氪](https://m.36kr.com/p/902182455423753)
- IPO (创业板) terminated Aug 2022 after 7 prospectus revisions and 67 exchange questions. [搜狐](https://www.sohu.com/a/573946480_121372837)
- **Extreme supplier concentration**: top-10 courses = 36.86% → 10.78% of online revenue (2018→2021); single star instructor 刘润 earned ¥4,839万 in revenue share 2017–2019; 薛兆丰's course alone sold 100万+ copies at ¥143 (~¥1.4亿 gross). [36氪](https://m.36kr.com/p/902182455423753), [观潮新消费](https://www.tidesight.com/news/1364613.html)
- Unit sold: packaged courses (¥9.9–365), memberships for 听书/ebooks, offline events. **Never "the knowledge itself, queried on demand."**
- AI moves 2025–2026: **Get笔记** app (AI assistant with scope switch: my notes / knowledge bases / **得到 App corpus** / web; public "知识广场" of shareable knowledge bases — a reviewer explicitly notes paid knowledge bases do NOT exist yet and proposes adding 付费 as future monetization); GetSeed AI recording card launched at 2026 New Year speech. So 得到 is turning its corpus into a RAG backend for its own AI tool — as a **retention/feature play, not a supplier marketplace**. [人人都是产品经理](https://www.woshipm.com/share/6277887.html), [中国日报](https://cn.chinadaily.com.cn/a/202601/01/WS69564d9ba310942cc4999cfa.html)

### 知识星球 — sells *community access + ongoing presence*
- Platform cut (official docs): personal 星球 **20%** on first ¥10万/yr, **10%** above; enterprise 星球 **10%/5%**. Historically 5% (2018), raised to 20% (Aug 2019), enterprise certification route restores ~94% take-home. [知识星球官方对比文档](https://doc.zsxq.com/zsxq-vs-xiaoe.html), [百度知道](https://zhidao.baidu.com/question/995421504439694979.html)
- What sells: annual-fee paid community (¥88–999/yr typical). The value is the **living 群主**: daily updates, monthly Q&A quota, insider files, anonymity for sensitive questions. Example: 汽车 podcast host, ¥88/yr, 2,000+ members, high daily activity. [小宇宙 shownotes](https://www.xiaoyuzhoufm.com/episode/6725ef8a9c89ecbc987e958f)
- A static archive with a dead 群主 churns. This is the clearest proof that **access-to-a-person/community**, not content hosting, is the paid unit.

### 小鹅通 — SaaS, not a marketplace (important negative case)
- Charges merchants ¥6,800 / 12,800 / 25,800 per **year** + 2% order service fee (with ¥125K–625K exemption quotas) + ~0.6% payment fees. **No forced revenue share, no consumer traffic, no discovery.** 160万 registered merchant clients by 2023. [小鹅通官网定价](https://www.xiaoe-tech.com/server_price), [站酷拆解](https://m.zcool.com.cn/article/ZMTUyOTI0MA==.html)
- Lesson: the biggest Chinese "knowledge commerce" winner sells **tools to people who already have audiences** — it never attempted the two-sided marketplace itself.

### Gumroad — digital files; distribution is the creator's problem
- Flat **10% + $0.50** per sale since 2023 (was sliding 8.5%→3.5%); **30%** on Discover marketplace sales; 40% on in-app iOS sales. [Sacra](https://sacra.com/c/gumroad/), [Swell](https://www.swell.is/content/gumroad-pricing)
- Earnings distribution (InsightRaider analysis of 146,271 products) **[UNVERIFIED, estimate]**: 44% of all products have earned exactly $0; median creator ~$72/month; <5% earn >$1,000/month; top 1% capture 99.5% of platform revenue. [InsightRaider](https://insightraider.com/en/answers/how-much-does-gumroad-cost-per-month)

### Udemy — courses; the graveyard-with-winners archetype
- Cut: instructor keeps **97%** on own-coupon sales, **37%** on organic marketplace sales, and **15%** of the Business subscription pool (cut 25%→20%→17.5%→15%, 2023→2026, SEC-disclosed). Merged into Coursera May 2026. [Udemy support](https://support.udemy.com/hc/en-us/articles/229605008-Instructor-revenue-share), [FreshLearn](https://freshlearn.com/blog/udemy-good-for-instructors/)
- Distribution (independent study of hundreds of thousands of courses): average instructor **$3,306/yr**; **75% earn <$1,000/yr**; ~1% earn >$50K/yr; top 1% take >50% of all instructor earnings; bottom 50% take ~1%. Pre-2020 instructors average ~$5,400/yr vs ~$2,100/yr for later joiners (accumulated reviews = moat). Udemy paid instructors $30M *less* in 2024 than 2023 while platform revenue grew 8%. [SellCoursesOnline](https://sellcoursesonline.com/udemy-earnings-study), [supatutor](https://supatutor.in/how-much-do-udemy-instructors-make/)
- Even here, "passive hosting" pays almost nothing; winners self-promote (97% channel) and keep catalogs fresh.

### Substack / Patreon — sells *recurring relationship + fresh content*
- Substack: 10% + Stripe. Patreon: flat **10%** for all new pages since Aug 4, 2025 (legacy 5/8/11–12%). [cartmango](https://cartmango.com/patreon-fees/), [SchoolMaker](https://schoolmaker.com/blog/patreon-pricing)
- Churn kills static archives: subscribers pay for **what comes next**, not the back catalog.

### Maven — sells *live cohorts* (high-ticket, active labor)
- 10% of enrollments; courses $800–2,500; self-reported average instructor ~$20K per cohort / ~$10K in year one; **only $14M total paid to instructors to date across the whole platform** — a niche success, not a mass market. [Maven](https://maven.com/maven/course-accelerator), [mihaelcacic](https://www.mihaelcacic.com/best/best-cohort-based-course-platforms/)

### 小红书店铺/专栏 — courses + 1:1 consults riding creator traffic
- 知识专栏 requires 10K followers; single lessons ¥99+, series ¥299–999, 1V1 consults ¥599–1,999/session. Case numbers: "魔都妈妈黛西" ~¥8万 in 3 months from ¥98–198 courses; "孙小杨" ¥49 course did ~¥5万 day one, ¥20–25万 cumulative before takedown in a platform crackdown on high-priced courses. Personal stores: 0 followers to open, commission ~5% (3% promo periods) over ¥10K/month. [人人都是产品经理](https://www.woshipm.com/operate/5676193.html), [脉脉](https://maimai.cn/article/detail?fid=1839043256&efid=QSKmYBI0-rd4oLIb3_8uzg)

**Answer to the key question:** No major platform has ever made "the knowledge itself, queried on demand" the sellable unit. The paid unit is always one of: structured course (transformation promise), community/access (relationship + freshness), subscription to future output, or bespoke human service.

---

## 2. Historical failures of per-answer / per-query knowledge payment

### Google Answers (2002–2006)
Users paid $2–200 per researched answer; researchers kept 75%. Shut down 2006 — could not sustain a user base against free alternatives (Yahoo Answers, forums). The canonical precedent that pay-per-answer loses to free. [HackerNoon](https://hackernoon.com/10-failed-startup-product-examples-by-google-microsoft-and-amazon)

### 分答 (May 2016) — the pay-per-answer shooting star
- 60-second voice answers, questioner pays answerer, eavesdroppers pay ¥1 split between both. Went viral (王思聪 et al.), then collapsed within ~3 months; Aug 2016 47-day shutdown; relaunched diminished, later absorbed/renamed.
- Autopsy numbers: **<3% of users ever asked a question; ~1.5% answered; ~0.08% of users (a few thousand 大V) carried 90% of transaction volume.** Content drifted from knowledge to gossip/private curiosity because 60s voice can't carry real knowledge; no community/social substrate; no moat — 知乎 (值乎), 微博问答, 雪球, 脉脉 all cloned the feature into apps that already had traffic. Economist 王福重's verdict at the time: supply and demand both fail — experts won't sit there for ¥10K, users don't have that many questions worth paying for since "很多信息可以百度". [36氪](https://m.36kr.com/p/1721160663041), [人民网](http://finance.people.com.cn/n1/2017/0623/c227865-29358915.html)

### 知乎 值乎 / Live → 盐选 — per-answer died; membership + web novels won
- 值乎 (pay-per-answer, 2016) never became material; 知乎 Live peaked early ("讲者时薪1.1万" PR) then faded. By 2019 paid membership was only ¥0.88亿 (13% of revenue); ads were 86%.
- What actually worked: **盐选会员** (¥198/yr all-you-can-read bundle) — became the #1 revenue line (58.5% of revenue in Q3 2025), peaking at ¥18.27亿 in 2023, now declining. Critically, growth came from **网文/爽文/悬疑故事**, not knowledge; monthly spend per paying user ~¥10.5; spun off as 盐言故事 app with IP/短剧 adaptation. Deep knowledge content shrank within the mix. [钛媒体](https://www.tmtpost.com/7973787.html), [经济导报](http://jjdb.sdenews.com/jjdb/jjdb/content/20251128/Articel01005MT.htm)
- Verdict from inside: "知识本身是很难变现的。要想让人掏钱，往往需要以满足一些功利性的目的为前提。" [CSDN/乱翻书 analysis](https://blog.csdn.net/pmcaff2008/article/details/121059464)

### Quora — every knowledge-payment scheme discontinued
- Quora Partner Program (paid question-askers) — killed in English Sept 2022, all languages Mar 2023 (spam incentive). Quora+ (2021) — marginal. Space Subscriptions + Ads Revenue Sharing — **discontinued Oct 2024**. Company pivoted monetization entirely to Poe (AI). [Wikipedia timeline](https://en.wikipedia.org/wiki/Quora)

### Mahalo (2007–2014)
"Human-powered search" / expert Q&A backed by Sequoia, CBS, News Corp, Musk. Became a content farm; Google Panda (Feb 2011) cut traffic, 10% layoffs immediately; pivoted repeatedly and dissolved into Inside.com. [IMDb/Tubefilter](https://www.imdb.com/name/nm2635537/news/)

### The exception that proves the rule: JustAnswer (2003– , profitable, $50M+ revenue)
- Customers pay $5 join fee + **$28–125/month membership** for unlimited questions to 12,000+ **credential-verified** human experts (doctors, lawyers, mechanics). Experts keep **20% → 50%** of fees by seniority; platform-claimed average expert earnings $2,000–7,000/month (top categories: appraisals $8,457/mo, tech $7,612/mo; wellness $1,167/mo) **[platform claims]**. Named cases: appraiser Nora Curl $124K in 2022; appliance tech Matthew Morrison $10–15K/month. [WalletHacks](https://wallethacks.com/justanswer-review/), [Sidehusl](https://sidehusl.com/justanswer/)
- Why it survived when Google Answers died: (1) sells **bespoke service on the customer's specific situation** (my dog, my car, my contract) with professional liability value — not reusable static answers; (2) **subscription pricing**, not per-answer micropayments; (3) credential gating creates supply-side trust.

**Why per-answer/per-query keeps failing:** information paradox (buyer can't judge answer value before paying; 分答's eavesdrop model partially solved this but hollowed out content), free substitutes (Baidu/Google then, LLMs now), too-low per-transaction value to retain quality supply, low purchase frequency, and zero platform moat — any app with traffic can bolt on the feature.

---

## 3. Data marketplaces: do small suppliers earn?

- **Snowflake Marketplace**: providers earned **$100M+ gross bookings in H1 2026, +277% YoY, 1,700+ transactions** — real and growing, but the named earners are **S&P Global, FactSet, Nasdaq, Dun & Bradstreet, AP, Crunchbase, Equilar** — enterprise data vendors with maintained pipelines, not individuals. 820+ providers / 3,400+ listings. [Snowflake blog](https://www.snowflake.com/en/blog/snowflake-marketplace-agentic-ai-growth/), [LSE Directory](https://www.londonstrategicedge.com/directory/alternative-data/snowflake-marketplace/)
- **AWS Data Exchange**: same shape — enterprise datasets cross-listed; no public evidence of meaningful small-supplier earnings. [Alation](https://www.alation.com/blog/what-is-aws-data-exchange/)
- **Datarade/Monda**: discovery/lead-gen layer, not transaction metering — >500 providers, >$5M/month in buyer RFX budgets, providers pay Monda SaaS fees for storefronts. Money is in B2B data *sales processes*, not passive listings. [Monda/Datarade](https://www.datacommercecloud.com/channel-integrations/datarade-marketplace)
- **Pattern**: data that sells is **fresh, maintained, enterprise-grade, compliance-documented**. No evidence anywhere of a long tail of small suppliers earning meaningful passive income from static datasets. Supplier-side distribution is a power law dominated by institutional vendors.

---

## 4. API marketplaces: the closest analog — and its warning

### RapidAPI (2015–2024) — boom to fire sale
- Peak: March 2022, $150M SoftBank-led Series D at **$1B valuation**; claimed 4M developers, 40,000+ APIs. Raised $272M total.
- Collapse: cut 50% of staff April 2023, then another round → **42 employees left (–82%)** by May 2023; founder Iddo Gino removed by board. **Nokia acquired it Nov 2024 for ~$106M — a 90% decline, below total capital raised.** [TechCrunch](https://techcrunch.com/2023/05/05/rapidapi-headcount-down-82-from-fresh-layoffs-less-than-two-weeks-after-cutting-50-of-staff/), [CheckThat](https://checkthat.ai/brands/rapidapi)
- Provider-side earnings were never disclosed; a Blind thread asking "Has anyone here tried selling APIs on RapidAPI? Did you make money?" is symptomatic **[anecdotal]**. Developers can call APIs directly; the marketplace's metering/billing middleman value proved thin.

### Apify Store — the healthiest supplier economy found
- Actor developers earn **80% of revenue minus platform usage costs**; typical pricing $1–10 per 1,000 results; rental model being sunset (2026) in favor of pay-per-event. [Apify docs](https://docs.apify.com/academy/actor-marketing-playbook/store-basics/how-actor-monetization-works)
- No published supplier earnings distribution **[gap]**. But note what an "Actor" is: a **maintained, running piece of code** that breaks when sites change. Suppliers who earn are doing continuous maintenance — again, not passive hosting of static assets.

---

## 5. The 2025–2026 "AI knowledge/agent asset" wave

- **得到/Get笔记**: corpus → AI assistant feature (section 1). No supplier marketplace; no paid third-party knowledge bases yet.
- **Poe (Quora) creator economy**: Oct 2023 revenue-share (up to $20/subscriber attributed; ZDNET reported "as much as $100 per subscriber and $100 per 1,000 messages"); Apr 2024 price-per-message (creators set per-message price, paid in USD from points). US-only at launch. **No public evidence of a meaningful creator income distribution** — Quora has published zero payout totals; the same company killed every previous creator-payment program. [TechCrunch](https://techcrunch.com/2024/04/09/poe-introduces-a-price-per-message-revenue-model-for-ai-bot-creators/), [ZDNET](https://www.zdnet.com/article/quoras-ai-chatbot-platform-poe-offers-bot-creators-cash-for-each-user-message/)
- **Coze (扣子)**: the "publish agent as **paid template**" program **has ended** ("将智能体发布为付费模板的活动已结束"); paid plugins are invite-only, enterprise-edition-only, settled via 火山引擎. ByteDance tried template payments and quietly shut the general program. [扣子官方文档](https://docs.coze.cn/guides_monetize)
- **Dify / Flowith template markets**: community templates, no evidence of meaningful paid supplier income **[gap — no monetization data found]**.
- **OpenClaw ClawHub**: ~95% free / ~5% paid skills ($10–200 each, Stripe Connect payouts, platform takes a flat fee). Self-reported seller income **$100–$1,000/month per well-targeted vertical skill**; dollar claims come from hype-adjacent indie-hacker media, not platform disclosures **[UNVERIFIED]**. Notably, the skills that sell wrap **costly APIs or encode active workflows** — again service/compute, not static knowledge. [OpenClaw Launch](https://openclawlaunch.com/guides/openclaw-skills-marketplace), [superframeworks](https://superframeworks.com/articles/openclaw-business-ideas-indie-hackers)

---

## 6. Synthesis: what separates earners from graveyards

**Across ~20 platforms and 20 years, every case where suppliers earned real money shares one or more of:**

1. **Transformation/outcome packaging** (得到 courses, Udemy, Maven, 小红书专栏): buyer pays for a promised change in themselves ("人格跃迁", a job skill), delivered as structured curriculum — often with live/cohort labor. Average Maven cohort ~$20K precisely because it is *live teaching*, i.e. fresh labor.
2. **Ongoing relationship / community / identity** (知识星球, Patreon, Substack): the asset is the continuing presence of the creator; static archives churn.
3. **Freshness as the product** (Substack, 盐选网文, Snowflake data feeds, AP licensing): buyers pay for the *flow*, not the stock. Snowflake's $100M half-year is enterprise pipelines updated continuously.
4. **Bespoke service on the buyer's specific situation** (JustAnswer, 在行): my dog, my contract — with credential/liability value an LLM or static KB can't easily replicate, priced as subscription not per-answer.
5. **Metered access to maintained running systems** (Apify actors, ClawHub skills wrapping paid APIs): the "knowledge" is inseparable from code that someone keeps alive.
6. **Distribution you already own** (Gumroad/小鹅通 self-referral economics, Udemy 97% coupon channel): platforms monetize best as *tools for people who bring their own audience*. Marketplace-provided demand exists but is ruthlessly power-lawed (top 1% take 50–99.5% everywhere measured).

**Every attempt at "passive hosting of static knowledge, sold per-query/per-answer, platform takes a cut" has failed or been discontinued:** Google Answers (2006), 分答 (2016), 值乎, Quora's QPP/Spaces (2022–2024), Coze paid templates (shut), and RapidAPI's metering marketplace (–90%). The failure modes repeat verbatim: free substitutes, pre-purchase information paradox, supply too expensive at per-query prices, demand too infrequent, and no moat against any platform that already has traffic.

**Direct implication for the evaluated model:** the historical record supports building **tools/infrastructure for knowledge sellers who bring their own buyers** (小鹅通/Gumroad economics — the only durably profitable shape) or selling **freshness/service/maintenance** — and contradicts the two-sided "static knowledge + AI retrieval + per-use payment + platform cut" shape, for which there is no successful precedent at any scale. The closest live experiments (Poe per-message, ClawHub paid skills, Get笔记 knowledge plaza) are all <2 years old with no disclosed supplier income of consequence; Coze already exited the template-payment experiment.

### Confidence notes
- Platform-cut figures: high confidence (official pricing/docs).
- Earnings distributions for Udemy/Gumroad: moderate — independent scrapes, not audited.
- Maven "$20K/cohort", JustAnswer "$2–7K/mo", ClawHub "$100–1K/mo/skill": platform-self-reported or hype-media — flagged above.
- No source found with real small-supplier earnings on AWS Data Exchange / Datarade / Snowflake — the absence itself is evidence.
