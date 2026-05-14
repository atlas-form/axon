use db_core::{
    DbContext, Repository,
    error::{BizResult, Error},
};
use sea_orm::{
    ActiveValue::{NotSet, Set, Unchanged},
    ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    sea_query::ExprTrait,
};
use time::OffsetDateTime;

use crate::{
    entity::openai_accounts,
    table::openai_accounts::dto::{
        OpenAiAccount, OpenAiAccountStatus, OpenAiAccountType, UpdateOpenAiAccount,
        UpdateOpenAiAccountToken, UpsertOpenAiAccount,
    },
};

db_core::impl_repository!(
    OpenAiAccountRepo,
    openai_accounts::Entity,
    openai_accounts::Model
);

pub struct OpenAiAccountService {
    repo: OpenAiAccountRepo,
}

impl OpenAiAccountService {
    pub fn new(db: DbContext) -> Self {
        Self {
            repo: OpenAiAccountRepo::new(db),
        }
    }

    pub async fn upsert_by_chatgpt_account_id(
        &self,
        input: UpsertOpenAiAccount,
    ) -> BizResult<OpenAiAccount> {
        if let Some(chatgpt_account_id) = input.chatgpt_account_id.as_deref()
            && let Some(existing) = self.get_by_chatgpt_account_id(chatgpt_account_id).await?
        {
            return self
                .update_token(existing.id, input.into_token_update(existing.id))
                .await;
        }

        let model = openai_accounts::ActiveModel {
            name: Set(input.name),
            status: Set(input.status.as_str().to_owned()),
            account_type: Set(input.account_type.as_str().to_owned()),
            email: Set(input.email),
            openai_subject: Set(input.openai_subject),
            chatgpt_account_id: Set(input.chatgpt_account_id),
            chatgpt_user_id: Set(input.chatgpt_user_id),
            organization_id: Set(input.organization_id),
            plan_type: Set(input.plan_type),
            access_token: Set(input.access_token),
            refresh_token: Set(input.refresh_token),
            id_token: Set(input.id_token),
            token_type: Set(input.token_type),
            scope: Set(input.scope),
            client_id: Set(input.client_id),
            token_expires_at: Set(input.token_expires_at),
            created_by: Set(input.created_by),
            updated_by: Set(input.updated_by),
            ..Default::default()
        };

        Self::from_model(self.repo.insert(model).await?)
    }

    pub async fn list_all(&self) -> BizResult<Vec<OpenAiAccount>> {
        let query = self.repo.query().order_by_asc(openai_accounts::Column::Id);
        self.repo
            .select_all(query)
            .await?
            .into_iter()
            .map(Self::from_model)
            .collect()
    }

    pub async fn get_by_id(&self, id: i64) -> BizResult<Option<OpenAiAccount>> {
        self.repo
            .find_by_id(id)
            .await?
            .map(Self::from_model)
            .transpose()
    }

    pub async fn get_by_chatgpt_account_id(
        &self,
        chatgpt_account_id: &str,
    ) -> BizResult<Option<OpenAiAccount>> {
        let query = self
            .repo
            .query()
            .filter(openai_accounts::Column::ChatgptAccountId.eq(chatgpt_account_id));

        self.repo
            .select_one(query)
            .await?
            .map(Self::from_model)
            .transpose()
    }

    pub async fn select_next_enabled(&self) -> BizResult<Option<OpenAiAccount>> {
        let query = self
            .repo
            .query()
            .filter(openai_accounts::Column::Status.eq(OpenAiAccountStatus::Enabled.as_str()))
            .order_by_asc(openai_accounts::Column::LastUsedAt)
            .order_by_asc(openai_accounts::Column::RequestCount)
            .order_by_asc(openai_accounts::Column::Id);

        self.repo
            .select_one(query)
            .await?
            .map(Self::from_model)
            .transpose()
    }

    pub async fn update(&self, input: UpdateOpenAiAccount) -> BizResult<OpenAiAccount> {
        let model = openai_accounts::ActiveModel {
            id: Unchanged(input.id),
            name: match input.name {
                Some(name) => Set(name),
                None => NotSet,
            },
            status: match input.status {
                Some(status) => Set(status.as_str().to_owned()),
                None => NotSet,
            },
            updated_by: Set(input.updated_by),
            ..Default::default()
        };

        Self::from_model(self.repo.update(model).await?)
    }

    pub async fn update_token(
        &self,
        id: i64,
        input: UpdateOpenAiAccountToken,
    ) -> BizResult<OpenAiAccount> {
        let model = openai_accounts::ActiveModel {
            id: Unchanged(id),
            status: Set(OpenAiAccountStatus::Enabled.as_str().to_owned()),
            email: Set(input.email),
            openai_subject: Set(input.openai_subject),
            chatgpt_account_id: Set(input.chatgpt_account_id),
            chatgpt_user_id: Set(input.chatgpt_user_id),
            organization_id: Set(input.organization_id),
            plan_type: Set(input.plan_type),
            access_token: Set(input.access_token),
            refresh_token: Set(input.refresh_token),
            id_token: Set(input.id_token),
            token_type: Set(input.token_type),
            scope: Set(input.scope),
            token_expires_at: Set(input.token_expires_at),
            last_refresh_at: Set(Some(OffsetDateTime::now_utc())),
            last_refresh_error: Set(None),
            updated_by: Set(input.updated_by),
            ..Default::default()
        };

        Self::from_model(self.repo.update(model).await?)
    }

    pub async fn mark_refresh_failed(&self, id: i64, error: String) -> BizResult<OpenAiAccount> {
        let model = openai_accounts::ActiveModel {
            id: Unchanged(id),
            status: Set(OpenAiAccountStatus::RefreshFailed.as_str().to_owned()),
            last_refresh_error: Set(Some(error)),
            ..Default::default()
        };

        Self::from_model(self.repo.update(model).await?)
    }

    pub async fn mark_used(&self, id: i64, at: OffsetDateTime) -> BizResult<()> {
        openai_accounts::Entity::update_many()
            .col_expr(openai_accounts::Column::LastUsedAt, at.into())
            .col_expr(
                openai_accounts::Column::RequestCount,
                sea_orm::sea_query::Expr::col(openai_accounts::Column::RequestCount).add(1),
            )
            .filter(openai_accounts::Column::Id.eq(id))
            .exec(self.repo.db())
            .await
            .map_err(Error::from)?;
        Ok(())
    }

    pub async fn delete_by_id(&self, id: i64) -> BizResult<u64> {
        Ok(self.repo.delete_by_id(id).await?.rows_affected)
    }

    fn from_model(model: openai_accounts::Model) -> BizResult<OpenAiAccount> {
        Ok(OpenAiAccount {
            id: model.id,
            name: model.name,
            status: OpenAiAccountStatus::try_from(model.status)?,
            account_type: OpenAiAccountType::try_from(model.account_type)?,
            email: model.email,
            openai_subject: model.openai_subject,
            chatgpt_account_id: model.chatgpt_account_id,
            chatgpt_user_id: model.chatgpt_user_id,
            organization_id: model.organization_id,
            plan_type: model.plan_type,
            access_token: model.access_token,
            refresh_token: model.refresh_token,
            id_token: model.id_token,
            token_type: model.token_type,
            scope: model.scope,
            client_id: model.client_id,
            token_expires_at: model.token_expires_at,
            last_refresh_at: model.last_refresh_at,
            last_refresh_error: model.last_refresh_error,
            last_used_at: model.last_used_at,
            request_count: model.request_count,
            created_by: model.created_by,
            updated_by: model.updated_by,
            created_at: model.created_at,
            updated_at: model.updated_at,
        })
    }
}

impl UpsertOpenAiAccount {
    fn into_token_update(self, id: i64) -> UpdateOpenAiAccountToken {
        UpdateOpenAiAccountToken {
            id,
            access_token: self.access_token,
            refresh_token: self.refresh_token,
            id_token: self.id_token,
            token_type: self.token_type,
            scope: self.scope,
            token_expires_at: self.token_expires_at,
            email: self.email,
            openai_subject: self.openai_subject,
            chatgpt_account_id: self.chatgpt_account_id,
            chatgpt_user_id: self.chatgpt_user_id,
            organization_id: self.organization_id,
            plan_type: self.plan_type,
            updated_by: self.updated_by,
        }
    }
}
