import { useCallback, useMemo, useState } from "react"
import { useTranslation } from "react-i18next"
import type { DataTableInsertActionConfig } from "@workspace/app-kit"
import { toast } from "@workspace/ui-components"
import {
  createOpenAiAuthorizeUrlApi,
  exchangeOpenAiOAuthApi,
  type OpenAiAuthorizeUrlResponse,
} from "@/api"
import { renderOpenAiOAuthFlowContent } from "./openai-oauth-flow-content"

const defaultRedirectUri = "http://localhost:1455/auth/callback"

export function useCreateOpenAiAccountInsertAction(
  invalidateOpenAiAccounts: () => Promise<unknown>
): DataTableInsertActionConfig {
  const { t } = useTranslation()
  const [name, setName] = useState("")
  const [authorization, setAuthorization] =
    useState<OpenAiAuthorizeUrlResponse | null>(null)
  const [code, setCode] = useState("")
  const [generating, setGenerating] = useState(false)
  const generateAuthorization = useCallback(async () => {
    setGenerating(true)
    try {
      const result = await createOpenAiAuthorizeUrlApi({
        redirectUri: defaultRedirectUri,
      })

      setAuthorization(result)
    } finally {
      setGenerating(false)
    }
  }, [])

  return useMemo(() => {
    const authorizationUrl = authorization
      ? ensureStateInUrl(authorization.authUrl, authorization.state)
      : ""

    return {
      label: t("admin.accounts.openAiAccounts.create.label"),
      dialogWidth: "wide",
      title: t("admin.accounts.openAiAccounts.create.title"),
      description: t("admin.accounts.openAiAccounts.create.description"),
      confirmLabel: t("admin.accounts.openAiAccounts.create.confirm"),
      renderContent: () =>
        renderOpenAiOAuthFlowContent({
          authorizationGenerated: Boolean(authorization),
          authorizationUrl,
          code,
          generating,
          name,
          t,
          onCodeChange: setCode,
          onCopyAuthorizationUrl: () =>
            void copyAuthorizationUrl(
              authorizationUrl,
              t("admin.accounts.openAiAccounts.create.copySuccess")
            ),
          onGenerateAuthorization: () => void generateAuthorization(),
          onNameChange: setName,
          onOpenAuthorizationUrl: () => window.open(authorizationUrl, "_blank"),
        }),
      onConfirm: async () => {
        if (!authorization) {
          throw new Error(
            t("admin.accounts.openAiAccounts.create.errors.authRequired")
          )
        }

        const parsedCallback = parseCallbackInput(code, authorization.state)

        if (!parsedCallback.code) {
          throw new Error(
            t("admin.accounts.openAiAccounts.create.errors.codeRequired")
          )
        }
        if (!parsedCallback.state) {
          throw new Error(
            t("admin.accounts.openAiAccounts.create.errors.stateRequired")
          )
        }

        await exchangeOpenAiOAuthApi({
          sessionId: authorization.sessionId,
          code: parsedCallback.code,
          state: parsedCallback.state,
          name: name.trim() || null,
        })

        setName("")
        setAuthorization(null)
        setCode("")
        await invalidateOpenAiAccounts()
        toast.success(t("admin.accounts.openAiAccounts.create.success"))
      },
    }
  }, [
    authorization,
    code,
    generating,
    generateAuthorization,
    invalidateOpenAiAccounts,
    name,
    t,
  ])
}

function parseCallbackInput(input: string, fallbackState: string) {
  const trimmed = input.trim()

  if (!trimmed) {
    return {
      code: "",
      state: "",
    }
  }

  if (trimmed.includes("?") || trimmed.includes("&")) {
    const params = parseCallbackParams(trimmed)
    const code = params.get("code")?.trim() ?? ""
    const state = params.get("state")?.trim() || fallbackState

    if (code) {
      return {
        code,
        state,
      }
    }
  }

  return {
    code: trimmed,
    state: fallbackState,
  }
}

function parseCallbackParams(input: string) {
  try {
    return new URL(input).searchParams
  } catch {
    const query = input.includes("?")
      ? input.slice(input.indexOf("?") + 1)
      : input
    return new URLSearchParams(query)
  }
}

function ensureStateInUrl(authUrl: string, state: string) {
  try {
    const url = new URL(authUrl)

    url.searchParams.delete("state")
    url.searchParams.append("state", state)

    return url.toString()
  } catch {
    const [baseUrl, hash = ""] = authUrl.split("#")
    const [path, query = ""] = baseUrl.split("?")
    const params = new URLSearchParams(query)
    params.delete("state")
    params.append("state", state)
    const normalizedHash = hash ? `#${hash}` : ""

    return `${path}?${params.toString()}${normalizedHash}`
  }
}

async function copyAuthorizationUrl(value: string, successMessage: string) {
  if (navigator.clipboard?.writeText) {
    await navigator.clipboard.writeText(value)
  } else {
    const textarea = document.createElement("textarea")
    textarea.value = value
    textarea.setAttribute("readonly", "true")
    textarea.style.position = "fixed"
    textarea.style.opacity = "0"
    document.body.appendChild(textarea)
    textarea.select()
    document.execCommand("copy")
    document.body.removeChild(textarea)
  }

  toast.success(successMessage)
}
