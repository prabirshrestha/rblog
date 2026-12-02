use laravel::config::Section;

#[derive(Debug, Clone, Section, serde::Serialize)]
pub struct Giscus {
    #[env("GISCUS_SCRIPT_SRC", default = "https://giscus.app/client.js")]
    pub script_src: String,

    #[env("GISCUS_REPO")]
    pub repo: Option<String>,

    #[env("GISCUS_REPO_ID")]
    pub repo_id: Option<String>,

    #[env("GISCUS_CATEGORY")]
    pub category: Option<String>,

    #[env("GISCUS_CATEGORY_ID")]
    pub category_id: Option<String>,

    #[env("GISCUS_MAPPING", default = "pathname")]
    pub mapping: String,

    #[env("GISCUS_REACTIONS_ENABLED", default = 1)]
    pub reactions_enabled: u32,

    #[env("GISCUS_EMIT_METADATA", default = 0)]
    pub emit_metadata: u32,

    #[env("GISCUS_CROSSORIGIN", default = "anonymous")]
    pub crossorigin: String,

    #[env("GISCUS_THEME", default = "preferred_color_scheme")]
    pub theme: String,

    #[env("GISCUS_LANG", default = "en")]
    pub lang: String,
}
