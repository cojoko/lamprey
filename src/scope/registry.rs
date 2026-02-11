use crate::scope::{DynScope, ResourceScope, ScopeWrapper};
use std::collections::HashMap;
use std::sync::Arc;

/// Registry of all available scopes, keyed by name and short names.
pub struct ScopeRegistry {
    scopes: Vec<Arc<dyn DynScope>>,
    by_name: HashMap<String, usize>,
}

impl ScopeRegistry {
    pub fn new() -> Self {
        Self {
            scopes: Vec::new(),
            by_name: HashMap::new(),
        }
    }

    /// Register a concrete ResourceScope. It is wrapped in ScopeWrapper for type erasure.
    pub fn register<S: ResourceScope>(&mut self, scope: S) {
        let idx = self.scopes.len();
        let name = scope.name().to_string();
        let short_names: Vec<String> =
            scope.short_names().iter().map(|s| s.to_string()).collect();

        let wrapped = Arc::new(ScopeWrapper::new(scope));
        self.scopes.push(wrapped);

        self.by_name.insert(name, idx);
        for sn in short_names {
            self.by_name.insert(sn, idx);
        }
    }

    /// Look up a scope by name or short name.
    pub fn get(&self, name: &str) -> Option<Arc<dyn DynScope>> {
        self.by_name.get(name).map(|&idx| self.scopes[idx].clone())
    }

    /// All registered scope names (primary names only, no short names).
    pub fn scope_names(&self) -> Vec<&str> {
        self.scopes.iter().map(|s| s.name()).collect()
    }

    /// All registered scopes.
    pub fn all(&self) -> &[Arc<dyn DynScope>] {
        &self.scopes
    }

    /// All names including short names, for fuzzy matching.
    pub fn all_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for scope in &self.scopes {
            names.push(scope.name());
            names.extend(scope.short_names());
        }
        names
    }

    /// Resolve a name (including short names) to the primary scope name.
    pub fn resolve_name(&self, input: &str) -> Option<String> {
        self.by_name
            .get(input)
            .map(|&idx| self.scopes[idx].name().to_string())
    }
}
