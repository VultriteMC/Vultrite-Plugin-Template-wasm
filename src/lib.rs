use vultrite_plugin_api_v0_2::{
    Context, Plugin, PluginMetadata, Result as PluginResult, Server, TextComponent,
    command::{Command, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const NAME: &str = "wasm-template";
const NODE: &str = "wasm-template:command.wasmping";

struct Template;
struct Ping;

impl CommandHandler for Ping {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        sender.send_message(TextComponent::text("Pong from the Wasm plugin!"));
        Ok(1)
    }
}

impl Plugin for Template {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: NAME.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Your name".into()],
            description: "Example Wasm plugin for Vultrite".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> PluginResult<()> {
        context.register_permission(&Permission {
            node: NODE.into(),
            description: "Use /wasmping".into(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;

        let names = ["wasmping".into(), "wping".into()];
        context.register_command(
            Command::new(&names, "Replies with pong").execute(Ping),
            NODE,
        );
        Ok(())
    }
}

register_plugin!(Template);
