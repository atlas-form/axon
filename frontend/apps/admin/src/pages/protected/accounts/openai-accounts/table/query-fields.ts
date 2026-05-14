import type {
  DataTableBuiltInQueryField,
  DataTableQueryField,
} from "@workspace/app-kit"
import type { TFunction } from "i18next"
import type { OpenAiAccountTableQuery } from "../types"

export function buildOpenAiAccountStatusOptions(t: TFunction) {
  return [
    {
      label: t("admin.accounts.openAiAccounts.table.status.enabled"),
      value: "enabled",
    },
    {
      label: t("admin.accounts.openAiAccounts.table.status.disabled"),
      value: "disabled",
    },
    {
      label: t("admin.accounts.openAiAccounts.table.status.refresh_failed"),
      value: "refresh_failed",
    },
  ] as const
}

export function buildOpenAiAccountBuiltInQueryFields(
  t: TFunction
): DataTableBuiltInQueryField<OpenAiAccountTableQuery>[] {
  return [
    {
      key: "keyword",
      type: "search",
      label: t("admin.accounts.openAiAccounts.table.query.keyword.label"),
      placeholder: t(
        "admin.accounts.openAiAccounts.table.query.keyword.placeholder"
      ),
    },
  ]
}

export function buildOpenAiAccountQueryFields(
  t: TFunction
): DataTableQueryField<OpenAiAccountTableQuery>[] {
  return [
    {
      key: "status",
      type: "select",
      label: t("admin.accounts.openAiAccounts.table.query.status.label"),
      placeholder: t(
        "admin.accounts.openAiAccounts.table.query.status.placeholder"
      ),
      options: buildOpenAiAccountStatusOptions(t).map((option) => ({
        label: option.label,
        value: option.value,
      })),
    },
    {
      key: "planType",
      type: "text",
      label: t("admin.accounts.openAiAccounts.table.query.planType.label"),
      placeholder: t(
        "admin.accounts.openAiAccounts.table.query.planType.placeholder"
      ),
    },
  ]
}
