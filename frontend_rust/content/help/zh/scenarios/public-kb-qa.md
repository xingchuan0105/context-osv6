---
title: 场景：对外公开知识库问答
description: 把产品手册、FAQ、规范文档收成项目并开公开分享，访客免登录直接提问；所有者付费、配额可控。
updated: 2026-10-14
---

## 场景

要给外部用户一个「点开就能问」的知识面——产品手册、接入 FAQ、合规/规范条文——又不想给每人发账号，也不想自己扛一套客服问答系统。

## 方案（对应真实能力）

1. 建项目，导入资料源：手册页面用 `add_url_source`，文档用上传编排（`create_upload` → PUT → `complete_upload` → `document_status`）。
2. 开库级分享：`access_level` 设为 link/public，拿到 `/shared/kb/<token>` 链接；可设访客每日问题上限。
3. 把链接挂到你的站点/文档里——访客打开即问，无需注册。
4. 费用与配额：访客问答计入所有者套餐与钱包；分享名额由套餐控制，超量按规则提示。
5. 运营回收：撤销链接、调整访问级别与限额都走分享设置（`workspace.share_update_settings` / `workspace.share_revoke_link`，用户态）。

## 现场试试

- 官方公开示例库（Ontology 教学/工程实践语料）：[打开并现场提问](https://app.contextlm.top/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f)

## 适合与否

- **适合**：帮助中心式问答、对外手册、投标/合规条文查询。
- **不适合**：需要按访客身份分权限答题（公开分享是单一公开面）；需要工单流转而非问答。

## 相关

- [对外分享的计费模型](/help/sharing/owner-pays) · [云端 API](/help/api-access) · [对比索引](/compare)
