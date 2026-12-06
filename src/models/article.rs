use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Article {
    /// 公開済みスコープ。現在時刻を引数で受け取る。
    pub fn published(now: Timestamp) -> laravel::db::Builder<Article> {
        Article::query().filter(Article::published_at.is_not_null() & Article::published_at.le(now))
    }
}

#[factory(Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Article> {
        create!(Article {
            title: fake.words(3),
            body: fake.paragraph(),
            published_at: None::<Timestamp>,
        })
    }

    pub fn published(self) -> Self {
        self.state(|article, _| article.published_at(Some(laravel::now().timestamp())))
    }
}
