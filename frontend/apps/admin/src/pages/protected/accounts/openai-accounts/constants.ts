import type { OpenAiAccountTableQuery } from "./types"

export const openAiAccountsQueryKey = [
  "admin",
  "openai-accounts",
  "rows",
] as const

export const openAiAccountInitialQuery: OpenAiAccountTableQuery = {
  keyword: "",
  status: "",
  planType: "",
}

export const openAiAccountPageSizeOptions = [10, 20, 50] as const
