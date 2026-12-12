# Project structure

```text
├── crates/
│   ├── lutma-cli/ # Command-line interface for lutma-core
│   │   ├── src/
│   │   │   ├── commands/
│   │   │   │   ├── theme/
│   │   │   │   │   ├── add.rs
│   │   │   │   │   ├── apply.rs
│   │   │   │   │   ├── list.rs
│   │   │   │   │   ├── mod.rs
│   │   │   │   │   └── remove.rs
│   │   │   │   └── mod.rs
│   │   │   ├── ui/
│   │   │   │   ├── execution.rs
│   │   │   │   ├── mod.rs
│   │   │   │   ├── progress.rs
│   │   │   │   └── status.rs
│   │   │   └── main.rs
│   │   └── Cargo.toml
│   ├── lutma-core/ # Core application logic and module implementations
│   │   ├── src/
│   │   │   ├── theme/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── ports.toml
│   │   │   │   └── windows_terminal.rs
│   │   │   └── lib.rs
│   │   └── Cargo.toml
│   └── lutma-gui/ # GPUI frontend that will integrate lutma-core functionality
│       ├── assets/
│       │   └── themes/
│       │       └── lutma.json
│       ├── src/
│       │   ├── components/
│       │   │   ├── dropdown.rs
│       │   │   ├── mod.rs
│       │   │   └── sidebar.rs
│       │   ├── views/
│       │   │   ├── mod.rs
│       │   │   └── settings.rs
│       │   ├── app.rs
│       │   ├── main.rs
│       │   └── theme.rs
│       └── Cargo.toml
├── .gitignore
├── ARCHITECTURE.md
├── Cargo.lock
├── Cargo.toml
├── justfile # Task recipes for Cargo and Tombi commands
├── mise.toml # Tooling management
├── README.md
└── tombi.toml
```

## Workspace architecture

All crates are placed within the `crates/` directory, where each crate has its own responsibilities.

- `lutma-core` contains the application logic, shared interfaces and module implementations. Modules are organised into separate directories within `src/`, allowing new functionality to be introduced without major changes to existing modules.
- `lutma-cli` is a terminal-friendly CLI that provides access to the functionality implemented in `lutma-core`. Currently, it has one functional module: the theme management module.
- `lutma-gui` is a native GPUI application that will integrate functionality from `lutma-core` once the basic modules work as intended. The GUI will provide an alternative way to interact with Lutma without duplicating the core application logic.

The CLI commands and terminal UI components are separated. Progress bars, status messages and execution time reporting are handled within `lutma-cli/src/ui/`, keeping terminal-specific presentation outside the core application logic.

## Currently implemented

### Theme management

Windows Terminal is the first supported application, with the following functionality:

- Theme addition - install one or more themes of your choice.
- Theme application - apply an already installed theme.
- Theme removal - remove one or more installed themes.
- Theme listing - display available themes or filter installed ones.

Each supported application implements the shared `ThemeManager` trait, making it easier to introduce support for additional applications in the future.

### Graphical interface

A minimal native GUI with Lutma branding, reusable components, a sidebar and a basic settings view. Integration with the core modules is planned for a later stage of development.

## Project scope

| Planned | Not planned |
| --- | --- |
| Support for additional applications | Support for every existing application |
| Support for community modules | Complex modules that do not fit within the scope of the project |
| Independently installable and removable modules | Duplicating application logic across the CLI and GUI |
| Package management | |
| GUI integration with core modules | |

## Architectural decisions

### Theme management

#### General principles

Theme management differs across applications, as each application has its own configuration format, directory structure and way of handling themes. Lutma does not enforce a single implementation for all supported applications.

Instead, the theme module defines a shared `ThemeManager` trait.

| Method | What does it do? |
| --- | --- |
| `add_theme()` | Install one or more themes. |
| `apply_theme()` | Apply an installed theme. |
| `remove_theme()` | Remove one or more installed themes. |
| `fetch_theme()` | Retrieve theme data from its registered source. |
| `list_themes()` | Retrieve available themes and their installation status. |

This approach allows each application to have its own theme management logic while maintaining a consistent interface across Lutma.

#### Theme registry

Theme metadata is stored in the static `ports.toml` registry, which is embedded into the application at compile time.

The `ThemeRegistry` structure is responsible for loading the registry and finding themes based on their target application, name and variant.

Each registry entry contains the following information:

| Field | Description |
| --- | --- |
| `theme_name` | Name of the theme. |
| `theme_variant` | Variant of the theme. |
| `app_port` | Identifier of the target application. |
| `app_name` | Display name of the target application. |
| `app_type` | Category of the target application. |
| `port_url` | URL pointing to the corresponding theme port. |

Adding a new theme or variant for an already supported application only requires a corresponding entry in `ports.toml`, provided that the theme follows the format expected by the existing implementation. Since the registry is embedded at compile time, changes currently require rebuilding Lutma.

A separate Rust implementation is not required for every individual theme.

#### Theme listing

Theme listing follows a common principle across supported applications. Available themes are retrieved from the registry and filtered according to the selected application.

However, the way Lutma determines whether a theme is installed depends on the application-specific implementation.

The `list_themes()` method returns registered themes together with their installation status. The `installed_only` parameter allows the results to be restricted to installed themes.

With the current embedded registry, listing themes does not require an internet connection.

#### Adding support for new applications

To introduce official support for a new application:

1. Create an application-specific `<app>.rs` file within `lutma-core/src/theme/`.
2. Implement the methods defined by the `ThemeManager` trait.
3. Register the new implementation in the theme module.
4. Apply platform-specific compilation restrictions where necessary.
5. Connect the implementation to the corresponding CLI commands.
6. Add the available theme ports to `ports.toml`.

Application-specific logic should remain within the corresponding backend rather than being duplicated across the CLI and GUI.

#### Official application support

Officially supported applications have their implementations maintained within `lutma-core`. Their application-specific architectural decisions are documented separately below.

##### Windows Terminal

Windows Terminal is the first implementation of the `ThemeManager` trait and is restricted to Windows through conditional compilation.

Its implementation is located in `lutma-core/src/theme/windows_terminal.rs`.

###### Theme addition

Themes are stored in a dedicated fragments folder to simplify theme management and keep `settings.json` as clean as possible.

The fragments folder is located at:

```text
%LOCALAPPDATA%/Microsoft/Windows Terminal/Fragments/Lutma/
```

Before adding a theme, its availability is checked against the static `ports.toml` registry.

If the theme is available, `fetch_theme()` downloads the corresponding theme data and checks whether it is a JSON object. The theme data is then placed inside a fragment using the `<theme_name>-<theme_variant>.json` naming convention.

Otherwise, an error is returned indicating that the requested theme is not available for the specified application.

The CLI allows multiple theme installations to run concurrently, in batches of up to four themes, since each theme is stored in a separate fragment.

###### Theme application

A theme must be added before it can be applied.

The `apply_theme()` method reads the installed fragment and retrieves the actual color scheme name. This avoids assuming that the registry identifier and the color scheme name used by Windows Terminal are identical.

The scheme name is then assigned to `profiles.defaults.colorScheme` within `settings.json`.

Before replacing the configuration, Lutma creates a backup and writes the updated configuration to a temporary file. The original configuration is replaced after the new content has been written and synchronised.

Applying an installed theme does not require an internet connection.

###### Theme removal

Removing a theme deletes its corresponding fragment, leaving other installed themes intact.

If the theme being removed is currently selected in `profiles.defaults.colorScheme`, Lutma explicitly switches the color scheme to `Campbell` before removing the fragment.

This is a deliberate architectural decision to prevent Windows Terminal from referencing a color scheme that no longer exists. Rather than relying on Windows Terminal to determine a fallback color scheme, Lutma handles this behaviour itself.

When the theme is not selected in the profile defaults, `settings.json` is not modified.

Removing an installed theme does not require an internet connection.

###### Configuration management

Windows Terminal configuration is currently resolved from:

```text
%LOCALAPPDATA%/Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json
```

The following private helper functions are used within the Windows Terminal implementation:

| Function | What does it do? |
| --- | --- |
| `resolve_settings_path()` | Resolve the path to the configuration file. |
| `resolve_fragment_path()` | Resolve the path to a theme fragment. |
| `resolve_scheme_name()` | Read and validate the color scheme name. |
| `resolve_profile_defaults()` | Access and validate the default profile settings. |
| `write_settings()` | Back up and replace the configuration file. |

The backup is stored as `settings.json.bak` and is replaced whenever Lutma performs another configuration modification.

Configuration replacement is handled using `NamedTempFile` instead of directly overwriting the original file.

Theme application and removal are performed sequentially within a CLI invocation to avoid conflicting writes to the same configuration file.

###### Current limitations

- Only the currently configured Windows Terminal settings location is supported.
- Configuration files are parsed as standard JSON.
- Theme application and fallback handling operate on `profiles.defaults.colorScheme`, without modifying individual profile overrides.
- Installation status is determined by the existence of the corresponding theme fragment.
- Theme removal and application operate on themes known to the embedded registry.

#### Community support

Support for community modules is planned for a later stage of development.

Community-provided themes for existing applications and community-provided implementations for new applications are separate concepts.

The architecture for distributing, installing and loading community modules has not yet been defined.