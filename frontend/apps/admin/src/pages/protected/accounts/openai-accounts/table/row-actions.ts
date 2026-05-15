import { createElement, useMemo, useRef } from "react"
import { useTranslation } from "react-i18next"
import type { DataTableRowActionsConfig } from "@workspace/app-kit"
import { toast } from "@workspace/ui-components"
import {
  deleteOpenAiAccountApi,
  refreshOpenAiAccountApi,
  updateOpenAiAccountApi,
} from "@/api"
import {
  EditOpenAiAccountDialogContent,
  type EditOpenAiAccountDialogContentHandle,
} from "../dialogs/edit-openai-account-dialog"
import type { OpenAiAccountRow } from "../types"

export function useOpenAiAccountRowActions(
  invalidateOpenAiAccounts: () => Promise<unknown>,
  onTestAccount: (row: OpenAiAccountRow) => void
): DataTableRowActionsConfig<OpenAiAccountRow> {
  const { t } = useTranslation()
  const editDialogHandlesRef = useRef(
    new Map<number, EditOpenAiAccountDialogContentHandle | null>()
  )

  return useMemo(() => {
    const setEditDialogHandle = (
      accountId: number,
      handle: EditOpenAiAccountDialogContentHandle | null
    ) => {
      if (handle) {
        editDialogHandlesRef.current.set(accountId, handle)
        return
      }

      editDialogHandlesRef.current.delete(accountId)
    }

    return {
      columnWidth: 128,
      edit: {
        label: t("admin.accounts.openAiAccounts.table.actions.edit.label"),
        title: (row) =>
          t("admin.accounts.openAiAccounts.table.actions.edit.title", {
            name: row.name,
          }),
        description: t(
          "admin.accounts.openAiAccounts.table.actions.edit.description"
        ),
        renderContent: ({ row }) =>
          createElement(EditOpenAiAccountDialogContent, {
            row,
            ref: (handle) => setEditDialogHandle(row.id, handle),
          }),
        onConfirm: async (row) => {
          const name =
            editDialogHandlesRef.current.get(row.id)?.getName() ?? row.name
          const trimmedName = name.trim()

          if (!trimmedName) {
            throw new Error(
              t("admin.accounts.openAiAccounts.edit.errors.nameRequired")
            )
          }

          await updateOpenAiAccountApi(row.id, {
            name: trimmedName,
            status: row.status,
          })
          await invalidateOpenAiAccounts()
          toast.success(
            t("admin.accounts.openAiAccounts.table.actions.edit.success")
          )
        },
      },
      delete: {
        label: t("admin.accounts.openAiAccounts.table.actions.delete.label"),
        title: (row) =>
          t("admin.accounts.openAiAccounts.table.actions.delete.title", {
            name: row.name,
          }),
        description: (row) =>
          t("admin.accounts.openAiAccounts.table.actions.delete.description", {
            name: row.name,
          }),
        confirmLabel: t(
          "admin.accounts.openAiAccounts.table.actions.delete.confirm"
        ),
        onConfirm: async (row) => {
          await deleteOpenAiAccountApi(row.id)
          await invalidateOpenAiAccounts()
          toast.success(
            t("admin.accounts.openAiAccounts.table.actions.delete.success")
          )
        },
      },
      moreItems: [
        {
          key: "test-connection",
          label: t("admin.accounts.openAiAccounts.table.actions.test.label"),
          onClick: (row) => onTestAccount(row),
        },
        {
          key: "refresh-token",
          label: t("admin.accounts.openAiAccounts.table.actions.refresh.label"),
          onClick: async (row) => {
            await refreshOpenAiAccountApi(row.id)
            await invalidateOpenAiAccounts()
            toast.success(
              t("admin.accounts.openAiAccounts.table.actions.refresh.success")
            )
          },
        },
        {
          key: "toggle-status",
          label: (row) =>
            row.status === "enabled"
              ? t("admin.accounts.openAiAccounts.table.actions.toggle.disable")
              : t("admin.accounts.openAiAccounts.table.actions.toggle.enable"),
          onClick: async (row) => {
            const nextStatus = row.status === "enabled" ? "disabled" : "enabled"

            await updateOpenAiAccountApi(row.id, {
              status: nextStatus,
            })
            await invalidateOpenAiAccounts()
            toast.success(
              nextStatus === "enabled"
                ? t(
                    "admin.accounts.openAiAccounts.table.actions.toggle.enabledSuccess"
                  )
                : t(
                    "admin.accounts.openAiAccounts.table.actions.toggle.disabledSuccess"
                  )
            )
          },
        },
      ],
    }
  }, [invalidateOpenAiAccounts, onTestAccount, t])
}
