//! MCP server (`docs/mvp/protocol.md` §5). Lands in M8; the MCP SDK dependency
//! is added then. Tool input schemas come from `a2_protocol::codegen::json_schemas`.

fn main() {
    eprintln!(
        "a2-mcp: not implemented until M8 (protocol v{})",
        a2_protocol::PROTOCOL_VERSION
    );
    std::process::exit(2);
}
