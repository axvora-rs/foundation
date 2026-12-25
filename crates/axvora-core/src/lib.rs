//! Infrastructure-independent contracts shared by AXVORA services.

use std::{any::Any, collections::BTreeMap, fmt, sync::Arc};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

mod dlp;
pub use dlp::{DataClass, DlpAction, DlpDecision, DlpError, DlpInspection, DlpPolicy, Finding};

/// A stable identifier for an application service.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct ServiceId(String);

impl ServiceId {
    /// Creates a service identifier from a non-empty, lowercase dotted name.
    ///
    /// # Examples
    ///
    /// ```
    /// use axvora_core::ServiceId;
    ///
    /// let id = ServiceId::new("billing.invoices").unwrap_or_else(|error| panic!("{error}"));
    /// assert_eq!(id.as_str(), "billing.invoices");
    ///
    /// // Uppercase letters and whitespace are rejected.
    /// assert!(ServiceId::new("Billing").is_err());
    /// assert!(ServiceId::new("billing invoices").is_err());
    /// assert!(ServiceId::new("").is_err());
    /// ```
    pub fn new(value: impl Into<String>) -> Result<Self, ServiceIdError> {
        let value = value.into();
        if value.is_empty()
            || !value.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || b".-_".contains(&byte)
            })
        {
            return Err(ServiceIdError(value));
        }
        Ok(Self(value))
    }

    /// Returns the identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for ServiceId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for ServiceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Error returned when a service identifier is malformed.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("invalid service identifier `{0}`; use lowercase ASCII letters, digits, '.', '-' or '_'")]
pub struct ServiceIdError(String);

/// Describes a startup dependency on another registered service.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServiceDependency {
    pub service: ServiceId,
    pub optional: bool,
}

impl ServiceDependency {
    pub fn required(service: ServiceId) -> Self {
        Self {
            service,
            optional: false,
        }
    }

    pub fn optional(service: ServiceId) -> Self {
        Self {
            service,
            optional: true,
        }
    }
}

/// A declared HTTP method and path, used to validate conflicts before startup.
///
/// Optional metadata fields allow a service or manifest to describe the
/// operation contract without coupling `axvora-core` to an HTTP framework or an
/// OpenAPI library. Fields default for backward-compatible deserialization of
/// existing manifests.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RouteContract {
    pub method: String,
    pub path: String,
    /// Stable operation identifier when one is declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    /// Short human summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Longer description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional tag (for example service/resource name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Declared contract name (for example `named-resource-v1`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    /// Declared parameters.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<RouteParamContract>,
    /// Declared request body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RouteBodyContract>,
    /// Declared responses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub responses: Vec<RouteResponseContract>,
}

/// A declared operation parameter.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RouteParamContract {
    pub name: String,
    /// Parameter location: `path`, `query`, or `header`.
    #[serde(rename = "in")]
    pub location: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// JSON Schema object for the parameter value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<serde_json::Value>,
}

/// A declared request body.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RouteBodyContract {
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// MIME type, defaults to `application/json` when omitted by generators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// JSON Schema object for the body payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<serde_json::Value>,
}

/// A declared response.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RouteResponseContract {
    /// HTTP status code as string, e.g. `200` or `default`.
    pub status: String,
    pub description: String,
    /// MIME type for the response content when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// JSON Schema object for the response payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<serde_json::Value>,
}

impl RouteContract {
    /// Creates a route contract with method and path only.
    pub fn new(method: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            path: path.into(),
            operation_id: None,
            summary: None,
            description: None,
            tag: None,
            contract: None,
            params: Vec::new(),
            request_body: None,
            responses: Vec::new(),
        }
    }
}

/// A named database dependency declared by a service without coupling core to
/// any database implementation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServiceDatabaseDependency {
    pub database: String,
    pub optional: bool,
}

impl ServiceDatabaseDependency {
    pub fn required(database: impl Into<String>) -> Self {
        Self {
            database: database.into(),
            optional: false,
        }
    }

    pub fn optional(database: impl Into<String>) -> Self {
        Self {
            database: database.into(),
            optional: true,
        }
    }
}

/// Static metadata used to validate and compose a service.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServiceDescriptor {
    pub id: ServiceId,
    pub version: String,
    #[serde(default)]
    pub dependencies: Vec<ServiceDependency>,
    #[serde(default)]
    pub required_capabilities: Vec<String>,
    #[serde(default)]
    pub optional_capabilities: Vec<String>,
    #[serde(default)]
    pub routes: Vec<RouteContract>,
    #[serde(default)]
    pub databases: Vec<ServiceDatabaseDependency>,
}

impl ServiceDescriptor {
    pub fn new(id: ServiceId, version: impl Into<String>) -> Self {
        Self {
            id,
            version: version.into(),
            dependencies: Vec::new(),
            required_capabilities: Vec::new(),
            optional_capabilities: Vec::new(),
            routes: Vec::new(),
            databases: Vec::new(),
        }
    }
}

/// Context available to service lifecycle hooks.
#[derive(Clone, Default)]
pub struct ServiceContext {
    pub application_name: String,
    resources: BTreeMap<String, Arc<dyn Any + Send + Sync>>,
}

impl ServiceContext {
    /// Creates an empty context for one application.
    ///
    /// # Examples
    ///
    /// ```
    /// use axvora_core::ServiceContext;
    ///
    /// let context = ServiceContext::new("billing");
    /// assert_eq!(context.application_name, "billing");
    /// ```
    pub fn new(application_name: impl Into<String>) -> Self {
        Self {
            application_name: application_name.into(),
            resources: BTreeMap::new(),
        }
    }

    /// Adds one typed resource to this service's isolated dependency context.
    ///
    /// Inserting a second resource under the same name replaces the first.
    pub fn insert_resource<T: Any + Send + Sync>(&mut self, name: impl Into<String>, resource: T) {
        self.resources.insert(name.into(), Arc::new(resource));
    }

    /// Returns a typed shared resource when the requested name and type match.
    ///
    /// # Examples
    ///
    /// ```
    /// use axvora_core::ServiceContext;
    ///
    /// let mut context = ServiceContext::new("billing");
    /// context.insert_resource("port", 8080_u16);
    ///
    /// assert_eq!(context.resource::<u16>("port").map(|value| *value), Some(8080));
    /// // A name/type mismatch and an unknown name both yield `None`.
    /// assert!(context.resource::<u32>("port").is_none());
    /// assert!(context.resource::<u16>("missing").is_none());
    /// ```
    pub fn resource<T: Any + Send + Sync>(&self, name: &str) -> Option<Arc<T>> {
        Arc::downcast(self.resources.get(name)?.clone()).ok()
    }
}

impl fmt::Debug for ServiceContext {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServiceContext")
            .field("application_name", &self.application_name)
            .field("resource_count", &self.resources.len())
            .finish()
    }
}

/// A framework service. Domain code can implement this contract without depending on AXVORA host APIs.
///
/// If the host's startup budget expires while `start` is running, the host calls `shutdown` to
/// release partially initialized state even though startup did not complete. Implementors must
/// support that transition. If a caller cancels a borrowed startup operation, the caller must
/// explicitly shut down the retained host state; consuming startup APIs cannot retain that state
/// after cancellation. If a `shutdown` future is cancelled before returning, the host may call it
/// again; implementors must make shutdown cancellation-safe and tolerate repeated calls.
#[async_trait]
pub trait Service: Send + Sync {
    fn descriptor(&self) -> ServiceDescriptor;

    async fn start(
        &mut self,
        _context: &ServiceContext,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn service_id(value: &str) -> ServiceId {
        ServiceId::new(value).unwrap_or_else(|error| panic!("{error}"))
    }

    #[test]
    fn service_id_accepts_lowercase_dotted_names() {
        for value in ["a", "billing.invoices", "svc-1_2", "0", "a.b-c_d0"] {
            assert_eq!(service_id(value).as_str(), value);
        }
    }

    #[test]
    fn service_id_rejects_empty_uppercase_and_separators() {
        for value in [
            "",
            "Billing",
            "billing invoices",
            "billing/invoices",
            "über",
            "a\n",
        ] {
            assert!(
                ServiceId::new(value).is_err(),
                "expected `{value}` to be rejected"
            );
        }
    }

    #[test]
    fn service_id_deserialization_validates() {
        let valid: ServiceId =
            serde_json::from_str("\"billing.invoices\"").unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(valid.as_str(), "billing.invoices");

        assert!(serde_json::from_str::<ServiceId>("\"Billing\"").is_err());
        assert!(serde_json::from_str::<ServiceId>("\"\"").is_err());
    }

    #[test]
    fn service_id_serializes_as_a_bare_string() {
        let value = service_id("billing.invoices");
        let encoded = serde_json::to_string(&value).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(encoded, "\"billing.invoices\"");
        assert_eq!(value.to_string(), "billing.invoices");
    }

    #[test]
    fn dependency_constructors_set_optionality() {
        let required = ServiceDependency::required(service_id("billing"));
        assert!(!required.optional);
        assert_eq!(required.service.as_str(), "billing");

        let optional = ServiceDependency::optional(service_id("billing"));
        assert!(optional.optional);
    }

    #[test]
    fn database_dependency_constructors_set_optionality() {
        let required = ServiceDatabaseDependency::required("primary");
        assert!(!required.optional);
        assert_eq!(required.database, "primary");

        let optional = ServiceDatabaseDependency::optional("analytics");
        assert!(optional.optional);
        assert_eq!(optional.database, "analytics");
    }

    #[test]
    fn descriptor_starts_empty_and_defaults_deserialize() {
        let descriptor = ServiceDescriptor::new(service_id("billing"), "1.2.3");
        assert_eq!(descriptor.version, "1.2.3");
        assert!(descriptor.dependencies.is_empty());
        assert!(descriptor.required_capabilities.is_empty());
        assert!(descriptor.optional_capabilities.is_empty());
        assert!(descriptor.routes.is_empty());
        assert!(descriptor.databases.is_empty());

        // Every collection is `#[serde(default)]`, so a minimal document decodes.
        let decoded: ServiceDescriptor =
            serde_json::from_str("{\"id\":\"billing\",\"version\":\"1.2.3\"}")
                .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(decoded.id.as_str(), "billing");
        assert!(decoded.dependencies.is_empty());
    }

    #[test]
    fn context_returns_only_matching_name_and_type() {
        let mut context = ServiceContext::new("billing");
        context.insert_resource("port", 8080_u16);
        context.insert_resource("name", String::from("billing"));

        assert_eq!(
            context.resource::<u16>("port").map(|value| *value),
            Some(8080)
        );
        assert_eq!(
            context
                .resource::<String>("name")
                .map(|value| value.as_str().to_owned()),
            Some(String::from("billing"))
        );
        assert!(context.resource::<u32>("port").is_none());
        assert!(context.resource::<u16>("missing").is_none());
    }

    #[test]
    fn context_replacing_a_resource_keeps_the_latest_value() {
        let mut context = ServiceContext::new("billing");
        context.insert_resource("flag", false);
        context.insert_resource("flag", true);

        assert_eq!(
            context.resource::<bool>("flag").map(|value| *value),
            Some(true)
        );
    }

    #[test]
    fn context_debug_redacts_resource_names_and_values() {
        let mut context = ServiceContext::new("billing");
        context.insert_resource("secret", String::from("super-secret-value"));
        let debug = format!("{context:?}");

        assert!(debug.contains("resource_count"));
        assert!(!debug.contains("secret"));
        assert!(!debug.contains("super-secret-value"));
    }

    #[test]
    fn default_lifecycle_hooks_are_noops() {
        struct Noop;

        #[async_trait]
        impl Service for Noop {
            fn descriptor(&self) -> ServiceDescriptor {
                ServiceDescriptor::new(service_id("noop"), "0.1.0")
            }
        }

        let mut service = Noop;
        let context = ServiceContext::new("test");
        futures::executor::block_on(async {
            service
                .start(&context)
                .await
                .unwrap_or_else(|error| panic!("{error}"));
            service
                .shutdown()
                .await
                .unwrap_or_else(|error| panic!("{error}"));
        });
        assert_eq!(service.descriptor().id.as_str(), "noop");
    }
}
