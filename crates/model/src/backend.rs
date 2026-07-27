pub trait LanguageModel {
    fn generate(&self, prompt: &str) -> String;
}
