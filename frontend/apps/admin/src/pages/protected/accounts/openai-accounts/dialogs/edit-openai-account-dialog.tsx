import { forwardRef, useImperativeHandle, useState } from "react"
import { useTranslation } from "react-i18next"
import { Input } from "@workspace/ui-components"
import type { OpenAiAccountRow } from "../types"

export interface EditOpenAiAccountDialogContentHandle {
  getName: () => string
}

export const EditOpenAiAccountDialogContent = forwardRef<
  EditOpenAiAccountDialogContentHandle,
  { row: OpenAiAccountRow }
>(function EditOpenAiAccountDialogContent({ row }, ref) {
  const { t } = useTranslation()
  const [name, setName] = useState(row.name)

  useImperativeHandle(
    ref,
    () => ({
      getName: () => name,
    }),
    [name]
  )

  return (
    <div className="grid gap-4 py-2">
      <div className="grid gap-2">
        <span className="text-sm font-medium">
          {t("admin.accounts.openAiAccounts.edit.fields.id")}
        </span>
        <span className="font-mono text-sm text-muted-foreground">
          {row.id}
        </span>
      </div>
      <div className="grid gap-2">
        <span className="text-sm font-medium">
          {t("admin.accounts.openAiAccounts.edit.fields.email")}
        </span>
        <span className="text-sm text-foreground">
          {row.email ?? t("admin.accounts.openAiAccounts.table.empty.value")}
        </span>
      </div>
      <div className="grid gap-2">
        <span className="text-sm font-medium">
          {t("admin.accounts.openAiAccounts.edit.fields.name")}
        </span>
        <Input
          value={name}
          onValueChange={setName}
          placeholder={t("admin.accounts.openAiAccounts.edit.namePlaceholder")}
        />
      </div>
    </div>
  )
})
