import { useMemo, useState } from "react"
import { useTranslation } from "react-i18next"
import { CheckCircle2, Play, XCircle } from "lucide-react"
import {
  Badge,
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Select,
  Spinner,
  Textarea,
  toast,
} from "@workspace/ui-components"
import { testOpenAiAccountApi } from "@/api"
import type { TestOpenAiAccountImageResponse } from "@/api"
import { TestOpenAiImagePreview } from "./test-openai-image-preview"
import type { OpenAiAccountRow } from "../types"

type TestStatus = "idle" | "testing" | "success" | "error"

const TEST_MODELS = [
  "gpt-5.4",
  "gpt-5.4-mini",
  "gpt-5.3-codex",
  "gpt-5.3-codex-spark",
  "gpt-5.5",
  "gpt-image-1",
  "gpt-image-1.5",
  "gpt-image-2",
]

export interface TestOpenAiAccountDialogProps {
  account: OpenAiAccountRow | null
  open: boolean
  onOpenChange: (open: boolean) => void
  onTested: () => Promise<unknown>
}

export function TestOpenAiAccountDialog({
  account,
  open,
  onOpenChange,
  onTested,
}: TestOpenAiAccountDialogProps) {
  const { t } = useTranslation()
  const [model, setModel] = useState(TEST_MODELS[0] ?? "gpt-5.4")
  const [prompt, setPrompt] = useState("hi")
  const [status, setStatus] = useState<TestStatus>("idle")
  const [lines, setLines] = useState<string[]>([])
  const [images, setImages] = useState<TestOpenAiAccountImageResponse[]>([])

  const modelOptions = useMemo(
    () => TEST_MODELS.map((item) => ({ label: item, value: item })),
    []
  )
  const isTesting = status === "testing"
  const isImageModel = model.toLowerCase().startsWith("gpt-image-")

  const appendLine = (line: string) => {
    setLines((current) => [...current, line])
  }

  const startTest = async () => {
    if (!account) return
    setStatus("testing")
    setImages([])
    setLines([
      t("admin.accounts.openAiAccounts.test.output.start", { model }),
      t("admin.accounts.openAiAccounts.test.output.request"),
    ])

    try {
      const result = await testOpenAiAccountApi(account.id, { model, prompt })
      appendLine(
        t("admin.accounts.openAiAccounts.test.output.status", {
          statusCode: result.statusCode,
          latencyMs: result.latencyMs,
        })
      )
      appendLine(result.output || t("admin.accounts.openAiAccounts.test.empty"))
      if (result.images.length > 0) {
        setImages(result.images)
        appendLine(
          t("admin.accounts.openAiAccounts.test.output.images", {
            count: result.images.length,
          })
        )
      }
      setStatus("success")
      await onTested()
      toast.success(t("admin.accounts.openAiAccounts.test.success"))
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err)
      appendLine(message)
      setStatus("error")
      toast.error(t("admin.accounts.openAiAccounts.test.error"))
    }
  }

  return (
    <Dialog
      open={open}
      onOpenChange={(nextOpen) => {
        if (!nextOpen && !isTesting) onOpenChange(false)
      }}
    >
      <DialogContent width="wide">
        <DialogHeader>
          <DialogTitle>
            {t("admin.accounts.openAiAccounts.test.title")}
          </DialogTitle>
          <DialogDescription>
            {t("admin.accounts.openAiAccounts.test.description")}
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-4">
          <div className="flex items-center justify-between rounded-md border bg-muted/40 p-3">
            <div className="min-w-0">
              <div className="truncate text-sm font-medium">
                {account?.name ?? "-"}
              </div>
              <div className="truncate text-xs text-muted-foreground">
                {account?.email ??
                  account?.chatgpt_account_id ??
                  t("admin.accounts.openAiAccounts.table.empty.value")}
              </div>
            </div>
            <Badge variant={account?.status === "enabled" ? "default" : "outline"}>
              {account
                ? t(
                    `admin.accounts.openAiAccounts.table.status.${account.status}`
                  )
                : "-"}
            </Badge>
          </div>

          <div className="grid gap-4 sm:grid-cols-[14rem_1fr]">
            <div className="space-y-2">
              <label className="text-sm font-medium">
                {t("admin.accounts.openAiAccounts.test.model")}
              </label>
              <Select
                value={model}
                onValueChange={(nextModel) => {
                  setModel(nextModel)
                  if (
                    nextModel.toLowerCase().startsWith("gpt-image-") &&
                    prompt.trim() === "hi"
                  ) {
                    setPrompt(
                      t("admin.accounts.openAiAccounts.test.imagePromptDefault")
                    )
                  }
                }}
                list={modelOptions}
                disabled={isTesting}
              />
            </div>
            <div className="space-y-2">
              <label className="text-sm font-medium">
                {t("admin.accounts.openAiAccounts.test.prompt")}
              </label>
              <Textarea
                value={prompt}
                onValueChange={setPrompt}
                rows={3}
                disabled={isTesting}
                placeholder={t(
                  isImageModel
                    ? "admin.accounts.openAiAccounts.test.imagePromptPlaceholder"
                    : "admin.accounts.openAiAccounts.test.promptPlaceholder"
                )}
              />
            </div>
          </div>

          <div className="min-h-44 max-h-64 overflow-y-auto rounded-md border border-zinc-700 bg-zinc-950 p-4 font-mono text-xs text-zinc-100">
            {lines.length === 0 ? (
              <div className="flex items-center gap-2 text-zinc-500">
                <Play className="size-4" />
                {t("admin.accounts.openAiAccounts.test.ready")}
              </div>
            ) : (
              lines.map((line, index) => (
                <div key={`${line}-${index}`} className="whitespace-pre-wrap">
                  {line}
                </div>
              ))
            )}
            {status === "testing" ? (
              <div className="mt-3 flex items-center gap-2 text-amber-300">
                <Spinner size="sm" />
                {t("admin.accounts.openAiAccounts.test.testing")}
              </div>
            ) : null}
            {status === "success" ? (
              <div className="mt-3 flex items-center gap-2 border-t border-zinc-800 pt-3 text-emerald-300">
                <CheckCircle2 className="size-4" />
                {t("admin.accounts.openAiAccounts.test.completed")}
              </div>
            ) : null}
            {status === "error" ? (
              <div className="mt-3 flex items-center gap-2 border-t border-zinc-800 pt-3 text-red-300">
                <XCircle className="size-4" />
                {t("admin.accounts.openAiAccounts.test.failed")}
              </div>
            ) : null}
          </div>

          <TestOpenAiImagePreview images={images} />
        </div>

        <DialogFooter>
          <Button
            variant="outline"
            disabled={isTesting}
            onClick={() => onOpenChange(false)}
          >
            {t("admin.accounts.openAiAccounts.test.close")}
          </Button>
          <Button disabled={isTesting || !account} onClick={startTest}>
            {isTesting ? (
              <Spinner size="sm" />
            ) : (
              <Play className="size-4" />
            )}
            {status === "idle"
              ? t("admin.accounts.openAiAccounts.test.start")
              : t("admin.accounts.openAiAccounts.test.retry")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
