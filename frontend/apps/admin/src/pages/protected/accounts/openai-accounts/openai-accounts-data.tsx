import { useCallback, useMemo } from "react"
import { useTranslation } from "react-i18next"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import type {
  DataTableFetchResult,
  DataTableSortState,
} from "@workspace/app-kit"
import { listOpenAiAccountsApi } from "@/api"
import { buildOpenAiAccountMetricCards } from "./metrics"
import { compareSortValues, getOpenAiAccountSortValue } from "./table/sort"
import {
  filterOpenAiAccounts,
  paginateOpenAiAccounts,
  sortOpenAiAccounts,
} from "./table/logic"
import { openAiAccountsQueryKey } from "./constants"
import type { OpenAiAccountRow, OpenAiAccountTableQuery } from "./types"

export function useOpenAiAccountsData() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()

  const loadOpenAiAccountRows = useCallback(async (): Promise<
    OpenAiAccountRow[]
  > => {
    const accounts = await listOpenAiAccountsApi()

    return accounts.map((account) => ({
      id: account.id,
      name:
        account.name?.trim() ||
        t("admin.accounts.openAiAccounts.data.fallbackName", {
          id: account.id,
        }),
      status: account.status,
      email: account.email ?? null,
      openai_subject: account.openaiSubject ?? null,
      chatgpt_account_id: account.chatgptAccountId ?? null,
      chatgpt_user_id: account.chatgptUserId ?? null,
      organization_id: account.organizationId ?? null,
      plan_type: account.planType ?? null,
      token_expires_at: account.tokenExpiresAt,
      last_refresh_at: account.lastRefreshAt ?? null,
      last_refresh_error: account.lastRefreshError ?? null,
      last_used_at: account.lastUsedAt ?? null,
      request_count: account.requestCount,
      created_at: account.createdAt,
      updated_at: account.updatedAt,
    }))
  }, [t])

  const openAiAccountsQuery = useQuery({
    queryKey: openAiAccountsQueryKey,
    queryFn: loadOpenAiAccountRows,
  })

  const metricCards = useMemo(
    () => buildOpenAiAccountMetricCards(openAiAccountsQuery.data ?? [], t),
    [openAiAccountsQuery.data, t]
  )

  const fetchData = useCallback(
    async ({
      page,
      pageSize,
      query,
      signal,
      sort,
    }: {
      page: number
      pageSize: number
      query: OpenAiAccountTableQuery
      signal: AbortSignal
      sort: DataTableSortState | null
    }): Promise<DataTableFetchResult<OpenAiAccountRow>> => {
      void signal
      const rows = await queryClient.ensureQueryData({
        queryKey: openAiAccountsQueryKey,
        queryFn: loadOpenAiAccountRows,
      })

      const filteredRows = filterOpenAiAccounts(rows, query)
      const sortedRows = sortOpenAiAccounts(
        filteredRows,
        sort,
        getOpenAiAccountSortValue,
        compareSortValues
      )

      return paginateOpenAiAccounts(sortedRows, page, pageSize)
    },
    [loadOpenAiAccountRows, queryClient]
  )

  const invalidateOpenAiAccounts = useCallback(
    () =>
      queryClient.refetchQueries({
        queryKey: openAiAccountsQueryKey,
      }),
    [queryClient]
  )

  return {
    metricCards,
    fetchData,
    invalidateOpenAiAccounts,
  }
}
