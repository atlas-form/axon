import { useTranslation } from "react-i18next"
import type { TestOpenAiAccountImageResponse } from "@/api"

export interface TestOpenAiImagePreviewProps {
  images: TestOpenAiAccountImageResponse[]
}

export function TestOpenAiImagePreview({
  images,
}: TestOpenAiImagePreviewProps) {
  const { t } = useTranslation()

  if (images.length === 0) return null

  return (
    <div className="grid gap-3 sm:grid-cols-2">
      {images.map((image, index) => (
        <a
          key={`${image.url.slice(0, 64)}-${index}`}
          href={image.url}
          target="_blank"
          rel="noreferrer"
          className="group overflow-hidden rounded-md border bg-muted/30"
        >
          <img
            src={image.url}
            alt={t("admin.accounts.openAiAccounts.test.imageAlt", {
              index: index + 1,
            })}
            className="aspect-square w-full object-contain"
          />
          <div className="border-t px-3 py-2 text-xs text-muted-foreground group-hover:text-foreground">
            {image.mimeType}
          </div>
        </a>
      ))}
    </div>
  )
}
