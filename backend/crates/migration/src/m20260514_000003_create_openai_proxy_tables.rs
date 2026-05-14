use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(OpenaiOauthSessions::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::SessionId)
                            .string_len(128)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::State)
                            .string_len(128)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::CodeVerifier)
                            .string_len(255)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::ClientId)
                            .string_len(128)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::RedirectUri)
                            .string_len(512)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::CreatedBy)
                            .uuid()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::ExpiresAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiOauthSessions::ConsumedAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .col(created_at_col())
                    .col(updated_at_col())
                    .index(
                        Index::create()
                            .name("uk_openai_oauth_sessions_session_id")
                            .col(OpenaiOauthSessions::SessionId)
                            .unique(),
                    )
                    .index(
                        Index::create()
                            .name("uk_openai_oauth_sessions_state")
                            .col(OpenaiOauthSessions::State)
                            .unique(),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(OpenaiAccounts::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(OpenaiAccounts::Id)
                            .big_integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(OpenaiAccounts::Name).string().not_null())
                    .col(ColumnDef::new(OpenaiAccounts::Status).string().not_null())
                    .col(
                        ColumnDef::new(OpenaiAccounts::AccountType)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(OpenaiAccounts::Email).string().null())
                    .col(
                        ColumnDef::new(OpenaiAccounts::OpenaiSubject)
                            .string()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::ChatgptAccountId)
                            .string()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::ChatgptUserId)
                            .string()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::OrganizationId)
                            .string()
                            .null(),
                    )
                    .col(ColumnDef::new(OpenaiAccounts::PlanType).string().null())
                    .col(
                        ColumnDef::new(OpenaiAccounts::AccessToken)
                            .text()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::RefreshToken)
                            .text()
                            .not_null(),
                    )
                    .col(ColumnDef::new(OpenaiAccounts::IdToken).text().null())
                    .col(ColumnDef::new(OpenaiAccounts::TokenType).string().null())
                    .col(ColumnDef::new(OpenaiAccounts::Scope).string().null())
                    .col(
                        ColumnDef::new(OpenaiAccounts::ClientId)
                            .string_len(128)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::TokenExpiresAt)
                            .timestamp_with_time_zone()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::LastRefreshAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::LastRefreshError)
                            .text()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::LastUsedAt)
                            .timestamp_with_time_zone()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OpenaiAccounts::RequestCount)
                            .big_integer()
                            .not_null()
                            .default(0),
                    )
                    .col(ColumnDef::new(OpenaiAccounts::CreatedBy).uuid().not_null())
                    .col(ColumnDef::new(OpenaiAccounts::UpdatedBy).uuid().null())
                    .col(created_at_col())
                    .col(updated_at_col())
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_openai_oauth_sessions_created_by_created_at")
                    .table(OpenaiOauthSessions::Table)
                    .col(OpenaiOauthSessions::CreatedBy)
                    .col(AuditColumns::CreatedAt)
                    .if_not_exists()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_openai_oauth_sessions_expires_at")
                    .table(OpenaiOauthSessions::Table)
                    .col(OpenaiOauthSessions::ExpiresAt)
                    .if_not_exists()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_openai_accounts_status_last_used_at")
                    .table(OpenaiAccounts::Table)
                    .col(OpenaiAccounts::Status)
                    .col(OpenaiAccounts::LastUsedAt)
                    .if_not_exists()
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_openai_accounts_created_by_created_at")
                    .table(OpenaiAccounts::Table)
                    .col(OpenaiAccounts::CreatedBy)
                    .col(AuditColumns::CreatedAt)
                    .if_not_exists()
                    .to_owned(),
            )
            .await?;

        manager
            .get_connection()
            .execute_unprepared(
                r#"
CREATE UNIQUE INDEX IF NOT EXISTS uk_openai_accounts_chatgpt_account_id
ON openai_accounts (chatgpt_account_id)
WHERE chatgpt_account_id IS NOT NULL;
"#,
            )
            .await?;

        create_updated_at_triggers(manager, &["openai_oauth_sessions", "openai_accounts"]).await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(
                Table::drop()
                    .table(OpenaiAccounts::Table)
                    .cascade()
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(
                Table::drop()
                    .table(OpenaiOauthSessions::Table)
                    .cascade()
                    .to_owned(),
            )
            .await?;

        Ok(())
    }
}

fn created_at_col() -> ColumnDef {
    let mut col = ColumnDef::new(AuditColumns::CreatedAt);
    col.timestamp_with_time_zone()
        .not_null()
        .default(Expr::current_timestamp());
    col
}

fn updated_at_col() -> ColumnDef {
    let mut col = ColumnDef::new(AuditColumns::UpdatedAt);
    col.timestamp_with_time_zone()
        .not_null()
        .default(Expr::current_timestamp());
    col
}

async fn create_updated_at_triggers(
    manager: &SchemaManager<'_>,
    table_names: &[&str],
) -> Result<(), DbErr> {
    manager
        .get_connection()
        .execute_unprepared(
            r#"
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;
"#,
        )
        .await?;

    for table_name in table_names {
        manager
            .get_connection()
            .execute_unprepared(&format!(
                r#"
DROP TRIGGER IF EXISTS trg_{table_name}_updated_at ON {table_name};
CREATE TRIGGER trg_{table_name}_updated_at
BEFORE UPDATE ON {table_name}
FOR EACH ROW
EXECUTE FUNCTION set_updated_at();
"#
            ))
            .await?;
    }

    Ok(())
}

#[derive(DeriveIden)]
enum AuditColumns {
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum OpenaiOauthSessions {
    Table,
    Id,
    SessionId,
    State,
    CodeVerifier,
    ClientId,
    RedirectUri,
    CreatedBy,
    ExpiresAt,
    ConsumedAt,
}

#[derive(DeriveIden)]
enum OpenaiAccounts {
    Table,
    Id,
    Name,
    Status,
    AccountType,
    Email,
    OpenaiSubject,
    ChatgptAccountId,
    ChatgptUserId,
    OrganizationId,
    PlanType,
    AccessToken,
    RefreshToken,
    IdToken,
    TokenType,
    Scope,
    ClientId,
    TokenExpiresAt,
    LastRefreshAt,
    LastRefreshError,
    LastUsedAt,
    RequestCount,
    CreatedBy,
    UpdatedBy,
}
