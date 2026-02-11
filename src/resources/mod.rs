pub mod example;

use crate::scope::registry::ScopeRegistry;

/// Register all scopes here. This is the primary user touch point.
pub fn register_all(registry: &mut ScopeRegistry) {
    registry.register(example::ExampleScope);
}
