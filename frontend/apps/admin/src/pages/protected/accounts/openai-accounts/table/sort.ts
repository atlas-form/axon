import type { OpenAiAccountRow } from "../types"

export function getOpenAiAccountSortValue(
  row: OpenAiAccountRow,
  columnKey: string
) {
  switch (columnKey) {
    case "name":
      return row.name
    case "email":
      return row.email ?? ""
    case "status":
      return row.status
    case "plan_type":
      return row.plan_type ?? ""
    case "token_expires_at":
      return Date.parse(row.token_expires_at) || 0
    case "last_refresh_at":
      return row.last_refresh_at ? Date.parse(row.last_refresh_at) || 0 : 0
    case "last_used_at":
      return row.last_used_at ? Date.parse(row.last_used_at) || 0 : 0
    case "request_count":
      return row.request_count
    default:
      return ""
  }
}

export function compareSortValues(
  left: string | number,
  right: string | number
) {
  if (typeof left === "number" && typeof right === "number") {
    return left - right
  }

  return String(left).localeCompare(String(right), "zh-CN")
}
