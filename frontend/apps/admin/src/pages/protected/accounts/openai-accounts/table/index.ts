import type {
  DataTableFetchResult,
  DataTableSortState,
} from "@workspace/app-kit"
import { useTranslation } from "react-i18next"
import { buildOpenAiAccountColumns } from "./columns"
import {
  buildOpenAiAccountBuiltInQueryFields,
  buildOpenAiAccountQueryFields,
} from "./query-fields"
import {
  openAiAccountInitialQuery,
  openAiAccountPageSizeOptions,
} from "../constants"
import { useOpenAiAccountRowActions } from "./row-actions"
import type { OpenAiAccountRow, OpenAiAccountTableQuery } from "../types"

export function useOpenAiAccountsTable(
  fetchData: (params: {
    page: number
    pageSize: number
    query: OpenAiAccountTableQuery
    signal: AbortSignal
    sort: DataTableSortState | null
  }) => Promise<DataTableFetchResult<OpenAiAccountRow>>,
  invalidateOpenAiAccounts: () => Promise<unknown>,
  onTestAccount: (row: OpenAiAccountRow) => void
) {
  const { t } = useTranslation()
  const rowActions = useOpenAiAccountRowActions(
    invalidateOpenAiAccounts,
    onTestAccount
  )

  return {
    columns: buildOpenAiAccountColumns(t),
    fetchData,
    getRowId: (row: OpenAiAccountRow) => row.id,
    initialPageSize: 10,
    initialQuery: openAiAccountInitialQuery,
    query: {
      builtInFields: buildOpenAiAccountBuiltInQueryFields(t),
      fields: buildOpenAiAccountQueryFields(t),
    },
    pageSizeOptions: openAiAccountPageSizeOptions,
    rowActions,
    bulkDelete: false,
    bulkUpdate: false,
    compactColumns: true,
    compactRows: true,
    fillWidth: false,
  } as const
}
