import type {
  OpenAiAccountRow,
  OpenAiAccountStatusFilter,
  OpenAiAccountTableQuery,
} from "../types"
import { mapStatusLabelToApiStatus } from "./status"

export function filterOpenAiAccounts(
  rows: readonly OpenAiAccountRow[],
  query: OpenAiAccountTableQuery
) {
  return rows.filter((row) => {
    const keyword = query.keyword.trim().toLowerCase()
    const planType = query.planType.trim().toLowerCase()
    const searchCandidates = [
      row.name,
      row.email ?? "",
      row.openai_subject ?? "",
      row.chatgpt_account_id ?? "",
      row.chatgpt_user_id ?? "",
      row.organization_id ?? "",
      row.plan_type ?? "",
      row.last_refresh_error ?? "",
    ]

    const matchesKeyword =
      keyword.length === 0 ||
      searchCandidates.some((candidate) =>
        candidate.toLowerCase().includes(keyword)
      )

    const matchesStatus =
      query.status.length === 0 ||
      mapStatusLabelToApiStatus(query.status as OpenAiAccountStatusFilter) ===
        row.status

    const matchesPlanType =
      planType.length === 0 ||
      (row.plan_type ?? "").toLowerCase().includes(planType)

    return matchesKeyword && matchesStatus && matchesPlanType
  })
}

export function sortOpenAiAccounts(
  rows: readonly OpenAiAccountRow[],
  sort: { columnKey: string; direction: "asc" | "desc" } | null,
  getSortValue: (row: OpenAiAccountRow, columnKey: string) => string | number,
  compareSortValues: (left: string | number, right: string | number) => number
) {
  if (!sort) return [...rows]

  return [...rows].sort((left, right) => {
    const leftValue = getSortValue(left, sort.columnKey)
    const rightValue = getSortValue(right, sort.columnKey)
    const result = compareSortValues(leftValue, rightValue)

    return sort.direction === "asc" ? result : -result
  })
}

export function paginateOpenAiAccounts(
  rows: readonly OpenAiAccountRow[],
  page: number,
  pageSize: number
) {
  const start = (page - 1) * pageSize
  const end = start + pageSize

  return {
    items: rows.slice(start, end),
    total: rows.length,
  }
}
