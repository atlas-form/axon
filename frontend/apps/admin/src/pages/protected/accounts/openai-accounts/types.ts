import type { OpenAiAccountStatus as ApiOpenAiAccountStatus } from "@/api"

export type OpenAiAccountStatusFilter = ApiOpenAiAccountStatus

export interface OpenAiAccountRow {
  id: number
  name: string
  status: ApiOpenAiAccountStatus
  email: string | null
  openai_subject: string | null
  chatgpt_account_id: string | null
  chatgpt_user_id: string | null
  organization_id: string | null
  plan_type: string | null
  token_expires_at: string
  last_refresh_at: string | null
  last_refresh_error: string | null
  last_used_at: string | null
  request_count: number
  created_at: string
  updated_at: string
}

export interface OpenAiAccountTableQuery {
  keyword: string
  status: "" | OpenAiAccountStatusFilter
  planType: string
}
