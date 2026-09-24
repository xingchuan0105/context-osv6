import type { MetadataRoute } from "next";

export const dynamic = "force-static";

export default function manifest(): MetadataRoute.Manifest {
  return {
    name: "Context OS",
    short_name: "Context OS",
    description: "可本地部署的个人 AI 知识库：文档入库即问答，答案引用到原文。ContextLM 旗下产品。",
    start_url: "/",
    display: "standalone",
    background_color: "#FFFFFF",
    theme_color: "#3542d4",
    icons: [
      {
        src: "/icon.svg",
        sizes: "76x76",
        type: "image/svg+xml",
        purpose: "any",
      },
      {
        src: "/apple-icon",
        sizes: "180x180",
        type: "image/png",
        purpose: "any",
      },
    ],
  };
}
