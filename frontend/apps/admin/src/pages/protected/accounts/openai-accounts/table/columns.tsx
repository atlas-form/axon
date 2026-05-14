import { CopyableText } from "@workspace/app-kit"
import { Badge } from "@workspace/ui-components/stable/badge"
import type { DataTableColumn } from "@workspace/app-kit"
import type { TFunction } from "i18next"
import { mapApiStatusToLabel } from "./status"
import type { OpenAiAccountRow } from "../types"

export function buildOpenAiAccountColumns(
  t: TFunction
): DataTableColumn<OpenAiAccountRow>[] {
  return [
    {
      key: "name",
      header: t("admin.accounts.openAiAccounts.table.columns.name"),
      width: 180,
      renderCell: (row) => <span className="font-medium">{row.name}</span>,
    },
    {
      key: "status",
      header: t("admin.accounts.openAiAccounts.table.columns.status"),
      width: 118,
      renderCell: (row) => (
        <Badge variant={row.status === "enabled" ? "default" : "outline"}>
          {mapApiStatusToLabel(row.status, t)}
        </Badge>
      ),
    },
    {
      key: "email",
      header: t("admin.accounts.openAiAccounts.table.columns.email"),
      width: 160,
      renderCell: (row) => renderEmptyable(row.email, t),
    },
    {
      key: "plan_type",
      header: t("admin.accounts.openAiAccounts.table.columns.planType"),
      width: 120,
      renderCell: (row) => renderEmptyable(row.plan_type, t),
    },
    {
      key: "chatgpt_account_id",
      header: t("admin.accounts.openAiAccounts.table.columns.chatgptAccountId"),
      width: 210,
      renderCell: (row) =>
        row.chatgpt_account_id ? (
          <CopyableText
            value={row.chatgpt_account_id}
            textClassName="font-mono text-sm"
          >
            {row.chatgpt_account_id}
          </CopyableText>
        ) : (
          renderEmptyable(null, t)
        ),
    },
    {
      key: "token_expires_at",
      header: t("admin.accounts.openAiAccounts.table.columns.tokenExpiresAt"),
      width: 180,
      renderCell: (row) => formatDateTime(row.token_expires_at),
    },
    {
      key: "last_refresh_at",
      header: t("admin.accounts.openAiAccounts.table.columns.lastRefreshAt"),
      width: 180,
      renderCell: (row) =>
        row.last_refresh_at
          ? formatDateTime(row.last_refresh_at)
          : renderEmptyable(null, t),
    },
    {
      key: "last_used_at",
      header: t("admin.accounts.openAiAccounts.table.columns.lastUsedAt"),
      width: 180,
      renderCell: (row) =>
        row.last_used_at
          ? formatDateTime(row.last_used_at)
          : renderEmptyable(null, t),
    },
    {
      key: "request_count",
      header: t("admin.accounts.openAiAccounts.table.columns.requestCount"),
      width: 112,
      renderCell: (row) => row.request_count,
    },
  ]
}

function renderEmptyable(value: string | null | undefined, t: TFunction) {
  const trimmed = value?.trim()

  return trimmed ? (
    trimmed
  ) : (
    <span className="text-sm text-(--app-muted-text)">
      {t("admin.accounts.openAiAccounts.table.empty.value")}
    </span>
  )
}

function formatDateTime(value: string) {
  const date = new Date(value)

  if (Number.isNaN(date.getTime())) {
    return value
  }

  return date.toLocaleString()
}
