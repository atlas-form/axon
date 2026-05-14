use db_core::{DbContext, Repository, error::BizResult};
use sea_orm::{
    ActiveValue::{Set, Unchanged},
    ColumnTrait, QueryFilter,
};
use time::OffsetDateTime;

use crate::{
    entity::openai_oauth_sessions,
    table::openai_oauth_sessions::dto::{CreateOpenAiOauthSession, OpenAiOauthSession},
};

db_core::impl_repository!(
    OpenAiOauthSessionRepo,
    openai_oauth_sessions::Entity,
    openai_oauth_sessions::Model
);

pub struct OpenAiOauthSessionService {
    repo: OpenAiOauthSessionRepo,
}

impl OpenAiOauthSessionService {
    pub fn new(db: DbContext) -> Self {
        Self {
            repo: OpenAiOauthSessionRepo::new(db),
        }
    }

    pub async fn create(&self, input: CreateOpenAiOauthSession) -> BizResult<OpenAiOauthSession> {
        let model = openai_oauth_sessions::ActiveModel {
            session_id: Set(input.session_id),
            state: Set(input.state),
            code_verifier: Set(input.code_verifier),
            client_id: Set(input.client_id),
            redirect_uri: Set(input.redirect_uri),
            created_by: Set(input.created_by),
            expires_at: Set(input.expires_at),
            ..Default::default()
        };

        Ok(Self::from_model(self.repo.insert(model).await?))
    }

    pub async fn get_by_session_id(
        &self,
        session_id: &str,
    ) -> BizResult<Option<OpenAiOauthSession>> {
        let query = self
            .repo
            .query()
            .filter(openai_oauth_sessions::Column::SessionId.eq(session_id));

        Ok(self.repo.select_one(query).await?.map(Self::from_model))
    }

    pub async fn consume(&self, id: i64, consumed_at: OffsetDateTime) -> BizResult<()> {
        let model = openai_oauth_sessions::ActiveModel {
            id: Unchanged(id),
            consumed_at: Set(Some(consumed_at)),
            ..Default::default()
        };
        self.repo.update(model).await?;
        Ok(())
    }

    pub async fn delete_expired(&self, now: OffsetDateTime) -> BizResult<u64> {
        let cond = sea_orm::Condition::all().add(openai_oauth_sessions::Column::ExpiresAt.lt(now));
        Ok(self.repo.delete_many(cond).await?.rows_affected)
    }

    fn from_model(model: openai_oauth_sessions::Model) -> OpenAiOauthSession {
        OpenAiOauthSession {
            id: model.id,
            session_id: model.session_id,
            state: model.state,
            code_verifier: model.code_verifier,
            client_id: model.client_id,
            redirect_uri: model.redirect_uri,
            created_by: model.created_by,
            expires_at: model.expires_at,
            consumed_at: model.consumed_at,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}
