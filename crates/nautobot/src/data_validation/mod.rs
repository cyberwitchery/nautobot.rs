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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// content types are referenced by an integer id.
    #[test]
    fn data_compliance_decodes() {
        let record: DataCompliance = serde_json::from_value(json!({
            "compliance_class_name": "DeviceRules",
            "object_id": "1f0c4a2e-8d3b-4c5e-9f6a-7b8c9d0e1f2a",
            "valid": false,
            "content_type": {
                "id": 13,
                "object_type": "contenttypes.contenttype",
                "url": "https://nautobot.example.com/api/extras/content-types/13/"
            }
        }))
        .unwrap();

        assert_eq!(record.content_type.id, Some(13));
    }
}
