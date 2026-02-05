pub struct AutomationApi;

impl AutomationApi {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, _script: &str) -> Result<(), String> {
        Err("automation engine not implemented".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execute_returns_not_implemented() {
        let api = AutomationApi::new();
        let err = api.execute("noop").expect_err("should return placeholder error");
        assert!(err.contains("not implemented"));
    }
}
