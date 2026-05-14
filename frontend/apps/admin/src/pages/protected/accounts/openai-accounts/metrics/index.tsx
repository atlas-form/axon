import { AlertTriangle, KeyRound, ShieldCheck, ShieldOff } from "lucide-react"
import type { MetricCardsItem } from "@workspace/app-kit"
import type { TFunction } from "i18next"
import type { OpenAiAccountRow } from "../types"

export function buildOpenAiAccountMetricCards(
  rows: readonly OpenAiAccountRow[],
  t: TFunction
): MetricCardsItem[] {
  return [
    {
      key: "all",
      label: t("admin.accounts.openAiAccounts.metrics.all.label"),
      value: `${rows.length}`,
      tail: t("admin.accounts.openAiAccounts.metrics.all.tail"),
      icon: <KeyRound className="size-4" />,
    },
    {
      key: "enabled",
      label: t("admin.accounts.openAiAccounts.metrics.enabled.label"),
      value: `${rows.filter((row) => row.status === "enabled").length}`,
      tail: t("admin.accounts.openAiAccounts.metrics.enabled.tail"),
      icon: <ShieldCheck className="size-4" />,
      variant: "success",
    },
    {
      key: "disabled",
      label: t("admin.accounts.openAiAccounts.metrics.disabled.label"),
      value: `${rows.filter((row) => row.status === "disabled").length}`,
      tail: t("admin.accounts.openAiAccounts.metrics.disabled.tail"),
      icon: <ShieldOff className="size-4" />,
      variant: "danger",
    },
    {
      key: "refresh-failed",
      label: t("admin.accounts.openAiAccounts.metrics.refreshFailed.label"),
      value: `${rows.filter((row) => row.status === "refresh_failed").length}`,
      tail: t("admin.accounts.openAiAccounts.metrics.refreshFailed.tail"),
      icon: <AlertTriangle className="size-4" />,
      variant: "warning",
    },
  ]
}
