import { useCallback, useState } from "react"
import { DataTable, MetricCards } from "@workspace/app-kit"
import { useOpenAiAccountsData } from "./openai-accounts-data"
import { useCreateOpenAiAccountInsertAction } from "./dialogs/create-openai-account-dialog"
import { TestOpenAiAccountDialog } from "./dialogs/test-openai-account-dialog"
import { useOpenAiAccountsTable } from "./table"
import type { OpenAiAccountRow, OpenAiAccountTableQuery } from "./types"

export default function OpenAiAccountsPage() {
  const [testAccount, setTestAccount] = useState<OpenAiAccountRow | null>(null)
  const { metricCards, fetchData, invalidateOpenAiAccounts } =
    useOpenAiAccountsData()
  const handleTestAccount = useCallback((row: OpenAiAccountRow) => {
    setTestAccount(row)
  }, [])
  const table = useOpenAiAccountsTable(
    fetchData,
    invalidateOpenAiAccounts,
    handleTestAccount
  )
  const insertAction = useCreateOpenAiAccountInsertAction(
    invalidateOpenAiAccounts
  )

  return (
    <div className="w-full min-w-0 space-y-4">
      <MetricCards items={metricCards} />

      <div className="flex h-[calc(100vh-22rem)] min-h-160 min-w-0 flex-1 overflow-hidden">
        <DataTable<OpenAiAccountRow, OpenAiAccountTableQuery>
          columns={table.columns}
          fetchData={table.fetchData}
          getRowId={table.getRowId}
          height="100%"
          initialPageSize={table.initialPageSize}
          initialQuery={table.initialQuery}
          insert={insertAction}
          query={table.query}
          bulkDelete={table.bulkDelete}
          bulkUpdate={table.bulkUpdate}
          pageSizeOptions={table.pageSizeOptions}
          rowActions={table.rowActions}
          compactColumns={table.compactColumns}
          compactRows={table.compactRows}
          fillWidth={table.fillWidth}
        />
      </div>

      <TestOpenAiAccountDialog
        account={testAccount}
        open={testAccount !== null}
        onOpenChange={(open) => {
          if (!open) setTestAccount(null)
        }}
        onTested={invalidateOpenAiAccounts}
      />
    </div>
  )
}
