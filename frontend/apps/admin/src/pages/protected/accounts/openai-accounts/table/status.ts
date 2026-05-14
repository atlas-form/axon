import type { OpenAiAccountStatus as ApiOpenAiAccountStatus } from "@/api"
import type { TFunction } from "i18next"
import type { OpenAiAccountStatusFilter } from "../types"

export function mapApiStatusToLabel(
  status: ApiOpenAiAccountStatus,
  t: TFunction
): string {
  return t(`admin.accounts.openAiAccounts.table.status.${status}`)
}

export function mapStatusLabelToApiStatus(
  status: OpenAiAccountStatusFilter
): ApiOpenAiAccountStatus {
  return status
}
