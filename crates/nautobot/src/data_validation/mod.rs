//! data validation endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.data_validation().regex_rules().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::resources;

resources! {
    DataValidationApi {
        data_compliance: DataComplianceApi = "data-validation/data-compliance/", "data compliance", DataCompliance;
        min_max_rules: MinMaxRulesApi = "data-validation/min-max-rules/", "min max rules", MinMaxValidationRule;
        regex_rules: RegexRulesApi = "data-validation/regex-rules/", "regex rules", RegularExpressionValidationRule;
        required_rules: RequiredRulesApi = "data-validation/required-rules/", "required rules", RequiredValidationRule;
        unique_rules: UniqueRulesApi = "data-validation/unique-rules/", "unique rules", UniqueValidationRule;
    }
}

/// api for data validation endpoints.
#[derive(Clone)]
pub struct DataValidationApi {
    client: Client,
}

impl DataValidationApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
}
