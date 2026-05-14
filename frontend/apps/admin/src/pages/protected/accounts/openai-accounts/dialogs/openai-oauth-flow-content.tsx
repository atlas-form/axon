import type { TFunction } from "i18next"
import { Button, Input, Textarea } from "@workspace/ui-components"
import { Copy, ExternalLink, Link2, RefreshCcw } from "lucide-react"

const stepNumberClassName =
  "flex size-7 shrink-0 items-center justify-center rounded-full bg-primary text-sm font-semibold text-primary-foreground"

export interface OpenAiOAuthFlowContentProps {
  authorizationGenerated: boolean
  authorizationUrl: string
  code: string
  generating: boolean
  name: string
  state: string
  t: TFunction
  onCodeChange: (value: string) => void
  onCopyAuthorizationUrl: () => void
  onGenerateAuthorization: () => void
  onNameChange: (value: string) => void
  onOpenAuthorizationUrl: () => void
  onStateChange: (value: string) => void
}

export function renderOpenAiOAuthFlowContent({
  authorizationGenerated,
  authorizationUrl,
  code,
  generating,
  name,
  state,
  t,
  onCodeChange,
  onCopyAuthorizationUrl,
  onGenerateAuthorization,
  onNameChange,
  onOpenAuthorizationUrl,
  onStateChange,
}: OpenAiOAuthFlowContentProps) {
  return (
    <div className="grid max-h-[72vh] min-w-0 gap-4 overflow-y-auto py-2 pr-1">
      <div className="grid gap-4 rounded-md border border-border bg-muted/20 p-4">
        <div className="grid gap-2">
          <span className="text-sm font-medium">
            {t("admin.accounts.openAiAccounts.create.fields.name.label")}
          </span>
          <Input
            value={name}
            onValueChange={onNameChange}
            placeholder={t(
              "admin.accounts.openAiAccounts.create.fields.name.placeholder"
            )}
          />
        </div>
      </div>

      <div className="grid min-w-0 gap-4 border-l border-primary/50 pl-4">
        <div className="grid min-w-0 gap-3 rounded-md border border-primary/70 bg-primary/5 p-4">
          <div className="flex min-w-0 items-start gap-3">
            <span className={stepNumberClassName}>1</span>
            <div className="grid min-w-0 flex-1 gap-3">
              <div className="flex min-w-0 items-center justify-between gap-3">
                <span className="text-sm font-semibold">
                  {t("admin.accounts.openAiAccounts.create.steps.generate")}
                </span>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={generating}
                  onClick={onGenerateAuthorization}
                >
                  {authorizationGenerated ? (
                    <RefreshCcw className="size-4" />
                  ) : (
                    <Link2 className="size-4" />
                  )}
                  {authorizationGenerated
                    ? t(
                        "admin.accounts.openAiAccounts.create.generate.regenerate"
                      )
                    : generating
                      ? t(
                          "admin.accounts.openAiAccounts.create.generate.loading"
                        )
                      : t(
                          "admin.accounts.openAiAccounts.create.generate.label"
                        )}
                </Button>
              </div>

              {authorizationGenerated ? (
                <div className="flex flex-wrap items-center gap-2">
                  <span className="border-success/50 bg-success/10 text-success rounded-md border px-3 py-2 text-sm">
                    {t(
                      "admin.accounts.openAiAccounts.create.authorizationReady"
                    )}
                  </span>
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={onCopyAuthorizationUrl}
                  >
                    <Copy className="size-4" />
                    {t("admin.accounts.openAiAccounts.create.copyAuthUrl")}
                  </Button>
                </div>
              ) : null}
            </div>
          </div>
        </div>

        <div className="grid gap-3 rounded-md border border-primary/70 bg-primary/5 p-4">
          <div className="flex items-start gap-3">
            <span className={stepNumberClassName}>2</span>
            <div className="grid gap-3">
              <span className="text-sm font-semibold">
                {t("admin.accounts.openAiAccounts.create.steps.open")}
              </span>
              <span className="text-sm text-muted-foreground">
                {t("admin.accounts.openAiAccounts.create.openDescription")}
              </span>
              <div className="border-warning/60 bg-warning/10 text-warning-foreground rounded-md border px-3 py-2 text-sm">
                {t("admin.accounts.openAiAccounts.create.openWarning")}
              </div>
              <Button
                variant="secondary"
                size="sm"
                disabled={!authorizationGenerated}
                onClick={onOpenAuthorizationUrl}
              >
                <ExternalLink className="size-4" />
                {t("admin.accounts.openAiAccounts.create.openAuthUrl")}
              </Button>
            </div>
          </div>
        </div>

        <div className="grid gap-4 rounded-md border border-primary/70 bg-primary/5 p-4">
          <div className="flex items-start gap-3">
            <span className={stepNumberClassName}>3</span>
            <div className="grid flex-1 gap-4">
              <div className="grid gap-1">
                <span className="text-sm font-semibold">
                  {t("admin.accounts.openAiAccounts.create.steps.exchange")}
                </span>
                <span className="text-sm text-muted-foreground">
                  {t(
                    "admin.accounts.openAiAccounts.create.exchangeDescription"
                  )}
                </span>
              </div>

              <div className="grid gap-2">
                <span className="text-sm font-medium">
                  {t("admin.accounts.openAiAccounts.create.fields.code.label")}
                </span>
                <Textarea
                  value={code}
                  onValueChange={onCodeChange}
                  placeholder={t(
                    "admin.accounts.openAiAccounts.create.fields.code.placeholder"
                  )}
                  rows={3}
                />
              </div>

              <div className="grid gap-2">
                <span className="text-sm font-medium">
                  {t(
                    "admin.accounts.openAiAccounts.create.fields.returnState.label"
                  )}
                </span>
                <Input
                  value={state}
                  onValueChange={onStateChange}
                  placeholder={state}
                />
              </div>
            </div>
          </div>
        </div>
      </div>

      <span className="sr-only">{authorizationUrl}</span>
    </div>
  )
}
