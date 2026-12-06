//! Infrastructure-independent contracts shared by AXVORA services.

use std::{any::Any, collections::BTreeMap, fmt, sync::Arc};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// A stable identifier for an application service.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct ServiceId(String);

impl ServiceId {
    /// Creates a service identifier from a non-empty, lowercase dotted name.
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RouteContract {
    pub method: String,
    pub path: String,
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
    pub fn new(application_name: impl Into<String>) -> Self {
        Self {
            application_name: application_name.into(),
            resources: BTreeMap::new(),
        }
    }

    /// Adds one typed resource to this service's isolated dependency context.
    pub fn insert_resource<T: Any + Send + Sync>(&mut self, name: impl Into<String>, resource: T) {
        self.resources.insert(name.into(), Arc::new(resource));
    }

    /// Returns a typed shared resource when the requested name and type match.
    pub fn resource<T: Any + Send + Sync>(&self, name: &str) -> Option<Arc<T>> {
        Arc::downcast(self.resources.get(name)?.clone()).ok()
    }
}

impl fmt::Debug for ServiceContext {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServiceContext")
            .field("application_name", &self.application_name)
            .field("resource_names", &self.resources.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// A framework service. Domain code can implement this contract without depending on AXVORA host APIs.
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
