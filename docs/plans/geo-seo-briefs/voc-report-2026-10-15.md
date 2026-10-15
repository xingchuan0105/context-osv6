# VOC 调研：知识库产品用户痛点分级（中英双圈）

**日期**: 2026-10-15
**方法**: 双路后台采集，~80 次检索。英文圈：Reddit / HN / G2 / OpenAI 论坛 / GitHub issues（AnythingLLM、Open WebUI、Dify、RAGFlow、Quivr）。中文圈：知乎 / V2EX / LINUX DO / 即刻 / 掘金 / GitHub issues（cherry-studio、FastGPT、RAGFlow、WeKnora）/ MaxKB 论坛 / Obsidian 中文论坛。
**证据口径**: 每条痛点尽量带用户原话 + 来源 URL + 信号强度（孤例/多源）。公众号评论区与小红书原帖基本不可索引，相关证据标注为二手转述。
**用途**: `/compare/*` 与 `/scenarios/*` 重写的卖点原料；所有落到页面的表述必须逐条核实产品事实后再写。

---

## 痛点总榜（跨双语圈合并，按频次×烈度排序）

| 级别 | 痛点簇 | 一句话 |
|---|---|---|
| ★★★ | 检索质量 | 「东西明明在里面，就是搜不出来」——所有产品通病 |
| ★★★ | 入库解析 | PDF 表格/图/扫描件丢失，「导入成功」≠入库合格 |
| ★★★ | 引用不可信 | 引用存在 ≠ 引用正确；点引用看到的是 transcript 不是原文页 |
| ★★★ | 分享墙 | 「我能问，客户/同事不能问」——访客被账号墙挡住 |
| ★★ | 语料上限 | NotebookLM 50 源、ChatGPT 20 文件、ima 2GB——接近上限精度就掉 |
| ★★ | 时效性 | 快照过期不更新、删了的源还在答、「改几个字要重新导入」 |
| ★★ | 按席位收费 | 「50 个人每月看一次，要买 50 个席位」 |
| ★★ | 数据主权 | 导出几乎不可能（ima/语雀「坟墓」论）、不敢传云端 |
| ★★ | Agent 接入饥渴 | 「快给 NotebookLM 加个 API」；用户自建 mcp-obsidian 4.5k star |
| ★ | 生态绑定 | ima 只有微信登录、腾讯系三处知识库不互通 |
| ★ | 折腾成本 | Obsidian+AI「要是能更傻瓜一点就好了」 |
| ★ | 权限越界 | 飞书 AI「我也没问它啊就把资料发给 AI 了」；ima 混入平台库 |

---

## 簇 1｜检索质量：「明明存了，就是搜不到」（最强信号，双语同构）

- cherry-studio issue #2753（800 篇文献库）："每次回答只能调用部分文档，**明确知道知识库文献有的内容却无法搜索回答不出**"；官方承认片段上限 30。— https://github.com/CherryHQ/cherry-studio/issues/2753
- MaxKB 论坛："**明明知识库的切片里有，但就是搜索不出来**"。— https://bbs.fit2cloud.com/t/topic/10809
- FastGPT #2791：搜"上海交通大学"被分词成"上海/交通/大学"全捞出来，无法精确检索。— https://github.com/labring/FastGPT/issues/2791
- Dify（LINUX DO）：默认分段把每句切成独立块，"按角色名取回 10 个块 8 个只有名字"；跟帖"分块的好坏直接决定检索质量"。— https://linux.do/t/topic/421146
- V2EX："通过 dify 搭建了企业内部知识库问答机器人，**但是效果非常差**"。— https://www.v2ex.com/t/1115570
- Notion AI（r/Notion）："it doesn't know your workspace, it just searches it"；G2："even if I give it the exact title of the document"。
- Notion 中文搜索（V2EX）："**垃圾 notion 中文搜索就是不行**……可惜上车容易下车难了"。— https://www.v2ex.com/t/1038393
- Obsidian 自带搜索（HN）："should be more like Google and less like matching substrings"。
- AnythingLLM：超过 5 个文件结果开始崩；66 页繁体中文 PDF 嵌入失败（#819、#3649、#2007）。
- Open WebUI：1500 个 PDF 选定文件仍返回 "No source found"（#17700）。
- HN 本地 RAG："**As expected the more documents we feed the lower the accuracy**"。— https://news.ycombinator.com/item?id=41968366
- ima（知乎转述）："复杂问题检索经常出现'答非所问'""无法直接检索知识库里面的文件内容"。

## 簇 2｜分享墙：「我能问，我客户不能问」（与我们定位完全重叠）

**竞品机制事实（可查证）：**
- ima 共享知识库：访客仅 3 轮问答，继续用必须微信登录"加入知识库"；分享深绑微信生态。— https://www.ithome.com/0/821/076.htm
- NotebookLM：公开链接可分享，但访客**必须有 Google 账号**；官方明说 chat view 不能当"只让提问不让看原文"的保密手段；私下分享上限 50 人。— https://support.google.com/notebooklm/answer/16322204
- Notion AI："仅支持按整个工作区购买……**访客无法使用 Notion AI**"。— notionapp.cn
- 飞书 Aily 对外共享：要发布审批 + 外部人员仍需飞书账号。
- Custom GPT：ANYONE WITH THE LINK 分享，接收方点开要 ChatGPT Plus。— https://community.openai.com/t/can-not-share-my-custom-gpts/766386

**需求侧原话：**
- V2EX t/1141039："想做一个简单的知识库 AI，最基本的问答+检索知识库的能力**给客户用**"；"就想找一个自带支持**「登录/匿名」**的成熟产品"；楼中楼："你要给客户用，**显然不能是本地的**"。— https://www.v2ex.com/t/1141039
- HubSpot 用户："with NotebookLM we can't add individuals outside our domain!"（弃用）。
- AnythingLLM issue #117："share a workspace via a link that someone can click to access without a password"。
- Lansweeper："Is there a way to not have users log into the Portal to view KB articles?"
- 供给端佐证：LookHere.help、Askit、Knodo、灵悉等一批产品专门做"免登链接按次付费"——模式成立，但全是客服 bot 叙事，无人做"项目制知识库+agent 接入"。
- ima 顾问工作流警示："如果只想让别人提问不想让别人看具体内容，记得关掉【成员可查看文件内容】，不然资料会被转存"。

## 簇 3｜入库解析质量（技术硬伤，高频）

- NotebookLM 全转纯文本："tables, charts, images, schematics, and formulas"全丢；"You have to keep your PDF files open in another app"。— https://www.androidauthority.com/notebooklm-lacks-crucial-feature-3603778/
- FastGPT #3835："测试了几个手册型 PDF，**准确率几乎为 0**"——图片型手册无 OCR。
- RAGFlow 持续重灾区：#10260（DeepDoc 对扫描件/多栏挣扎）、#16334（rowspan/colspan 全丢）、#17298（乱码）。
- 腾讯自家 WeKnora：#2341 PDF 被解析为图片、#481 扫描件识别不了。
- ima（elmagnifico 实测）：相对路径图片不能解析、"图片没有联系上下文"。
- Cherry Studio 官方排错文档金句："判断解析是否合格，**不看'导入成功'四个字**"。
- Custom GPT 知识文件静默截断："20 files with 2-3 pages each is absurdly limited"。

## 簇 4｜幻觉 / 引用对不上

- ima（elmagnifico 实测）："四行内容都各说各话"的幻觉；知识库没有的内容"42 篇资料完全和这个问题没关系"；新老文档拼接出离谱答案。
- NotebookLM：律师报告"invented a clause that didn't exist"；对照研究"Source-Grounding Does Not Prevent Hallucinations"（Zenodo）。
- 引用验收断点（r/notebooklm）："the citation gets me 90% of the way there and then hands me a transcript"——看不到原文页。
- ima 检索混入平台共享库（少数派）："理想状态应该提供'仅搜索我的知识库'开关"。
- 技术词汇锚点（知乎）："**引用存在 ≠ 引用正确**"；幽灵引用、弱支撑引用。

## 簇 5｜语料上限

- NotebookLM 50 源是全 subreddit 最高票槽点；Plus 300 / Ultra 600；中文 workaround 视频"从 50 干到 500+"。— https://www.xda-developers.com/notebooklms-source-limit-is-its-biggest-problem/
- ChatGPT Projects 20 文件："simply not useable for large coding projects"。
- ima 容量史即抱怨史：1GB 实测 11MB 传 7 篇报满 → 2GB"不够用" → 30GB+拉人头扩容（每邀 1 人 +10GB）。
- 接近上限精度下降（XDA）；272 源比 1 源慢约 20 秒。
- 无跨 notebook 查询："Each notebook is isolated."

## 簇 6｜时效性：快照过期

- NotebookLM 静态副本："your notebook keeps analyzing the old version silently"；**删了的来源还在答**（"each notebook no longer seems to be an air-tight knowledge hub"）。
- ima："iMa 本身好像没有更新这个概念……改几个字都得重新走一遍导入流程"。— elmagnifico.tech/2025/08/26/iMa/
- 公众号日更博主："每发一篇文章都得手动保存成 word 传到知识库……每天来一次，**我吐了**"。— news.qq.com/rain/a/20240920A01O5P00
- Notion 官方教你手动打 "outdated"/"deprecated" 标签——新鲜度甩给用户维护。
- ChatGPT Projects："Even after I deleted the document"还在引用旧内容。

## 簇 7｜按席位收费 / 计费模型

- "We have 50 people who need to SEE the dashboard once a month, but we're paying for 50 full seats. **It's ridiculous.**"（最值钱的 owner-pays 论据）
- Notion AI：$10/人加购停售 → 绑进 Business $20/人/月；只能整 workspace 买；V2EX"吞了我半年 AI 订阅"（$220 降级退款连带取消）。— https://www.v2ex.com/t/1134820
- Notion guest：要账号 + ~$15/席；"50 clients = $750/month just for guest access"——整个第三方 portal 产业为绕开它存在。
- ima 反向案例：免费但容量走裂变扩容——社交绑架换空间。
- Chatbase credit 模式："18,000 credits gone in a single weekend"——槽点是不可预测性。

## 簇 8｜数据主权 / 导出锁定（中文圈烈度最高）

- V2EX："个人的知识库进入 ima 和腾讯体系，**导出几乎不可能，而且会越陷越深**"；"**一票否决的就是无法无损的导出**"；对照语雀"坟墓"论。— https://www.v2ex.com/t/1113642
- 导出难催生第三方工具：ima-downloader、yuque-exporter（issue 区是用户感谢+踩坑记录）。
- ima："存得进去"和"拿得出来"是两回事；官方导出"相当克制"。
- 隐私："公司政策是禁止任何数据上互联网"（V2EX t/1115234）；律师圈警告"上传客户文件一定要脱敏，否则 IMA 不担责"。
- 英文同构："confidential business information that I don't want to upload to cloud based services"（保险/税务/医疗文档）。

## 簇 9｜Agent 接入饥渴（中强，与我们 API/MCP 面正交）

- HN："**Slap an API on NotebookLM already!**"；民间出现 notebooklm-py/go 非官方客户端生态；付费 API 只有 Discovery Engine 企业线。
- r/notebooklm："the result is amazing. However... no API I can programmatically access"。
- V2EX t/1203455（最贴近我们的原话）："2 万多份文档……怎么能把本地的知识库接到 claude.ai 和 ChatGPT 去用，**免得老是需要上传**"。— https://www.v2ex.com/t/1203455
- Cursor 论坛：想让 Cursor 读公司 Confluence"架构决策的背景"——手工导出 workaround 也失败。
- mcp-obsidian ~4.5k star——用户自建管道证明产品没给。
- 中文圈 MCP 工具冒头但认知限于开发者圈；Obsidian 论坛配置劝退证明大众到不了这步。

## 簇 10｜生态绑定（ima 特有）

- 只能微信扫码登录（无邮箱/手机号）；"只能腾讯自家大模型，显得有点封闭"。
- 极客公园 ima 周年现场用户提问："ima、元宝、公众号后台三者都有知识库，**一套资料要传三个地方，但它们都是腾讯一家的**"——官方答：不打。— https://www.geekpark.net/news/355541
- "不能接入第三方 api""不能自动抓取公众号内容"。

## 簇 11｜折腾成本（Obsidian+AI）

- 中文论坛："Smart Connections 不太友好，**要是能更傻瓜一点就好了**"；"小白很难搞定配置"；国内用户还要解决 OpenAI 兼容 API、中文 Embedding、中文标点分 chunk。— forum-zh.obsidian.md/t/topic/31483
- 同步地狱："所有能想到的办法都试过最终从 obsidian 逃走的人表示，跨 iOS+Windows 的最好办法就是氪金买官方服务"。

## 簇 12｜权限越界 / 隐私警示（反面教材）

- 飞书 AI（LINUX DO）："随便问一点问题就自动 RAG 检索我所有聊天记录和有权限的文档……**我也没问它啊**"；查询留痕，"一般我们不用，也不敢用"。— linux.do/t/topic/979669
- Claude/Perplexity 分享链接曾被 Google 收录："'Share with a link' isn't supposed to mean 'broadcast on Google'"——我们公开分享页必须确认 noindex。

---

## 差异化定位原料（Context OS 能打的点）

| VOC 痛点 | 我们的对应能力 | 落页前需核实 |
|---|---|---|
| 访客要账号/要 Plus/只能问 3 轮 | `/shared/kb/<token>` 访客免登录无限问 | ✅ 已验证（两个 demo 库实测通） |
| 50 席位笑话 | 所有者付费，访客不花钱 | ✅ 计费模型现状 |
| NotebookLM 无 API、用户自建管道 | Cloud API + Local MCP 双轨是正式面 | ✅ 已上线 |
| 库之间串味、混入平台库 | 项目=边界，项目密钥即最小权限 | ✅ 架构事实 |
| 引用只给 transcript 不给原文 | 引用落到 source | ⚠️ 需核实引用点击后的落地形态 |
| 快照过期、改字重导 | 手动 reindex 原地替换式重编译（未变 chunk 复用判定）；删除级联清索引/facet；**无自动源感知**（DriftDetected 未接线）、重传不去重、URL 不回源重抓 | ⚠️ 半能打：只能写「删除即清出检索面」「原地重编译」，不能写「随源自动更新」 |
| 检索找不到"就在里面的东西" | Jev 编译式检索的中文/混合能力 | ⚠️ 不跟竞品比绝对命中率，只比机制差异（范式页已在做） |
| 导出坟墓 | 我们的导出/数据可带走承诺 | ⚠️ 需确认导出能力存在再写 |
| 分享链接被搜索引擎收录 | `/shared/kb/*` noindex | ⚠️ 需核实（已列入顺手验证项） |
| 中文分词烂 | 我们的中文分词表现 | ⚠️ 需实测，有 demo 库可直接验证 |

**绝不可写**：绝对命中率对比、"我们检索最准"这类无法核验的全称断言——对比页纪律是只写机制差异与可查证事实。

## 场景页需求侧结论（改"我能干什么"为"痛点→解法"叙事）

真实场景素材（都有用户原话背书）：
1. **咨询顾问/律师给客户建库**："最基本的问答+检索能力给客户用""只读权限""想让人提问不想让人看原文"——付费场景，对应 public-kb-qa。
2. **公众号/内容作者给读者建库**：元器案例 + "手动传 word 传到吐"——对应"内容随源更新"。
3. **教师给学生**：ima 官方主推方向 + "同学期末来要笔记"——drop link in group chat。
4. **开发者把库挂给 Claude/Cursor**："免得老是需要上传"——对应 agent-kb。
5. **团队替代"上传三份"**：腾讯系三个知识库不互通→一个库多处接。

弱信号诚实标注：MCP/agent 接入在中文大众圈无认知（开发圈层需求）；小红书/公众号评论区取证未完成（渠道不可索引，非无信号）。
