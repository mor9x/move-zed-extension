use zed_extension_api::{
    self as zed,
    lsp::{Completion, CompletionKind},
    serde_json::{self, json},
    CodeLabel, CodeLabelSpan, LanguageServerId, Result,
};

/// The standalone language server binary, installed with `suiup install move-analyzer`
/// (or built with `cargo install --git https://github.com/MystenLabs/sui sui-move-lsp`).
const MOVE_ANALYZER: &str = "move-analyzer";

/// The Sui CLI ships the same language server behind its hidden `analyzer` subcommand.
const SUI: &str = "sui";

const SERVER_NOT_FOUND: &str = "Could not find `move-analyzer` or `sui` on your PATH. \
    Install one of them (for example `suiup install move-analyzer@mainnet` or \
    `suiup install sui@mainnet`), or set `lsp.move-language-server.binary.path` \
    in your Zed settings.";

/// Move's primitive types, which move-analyzer offers as keyword completions.
const PRIMITIVE_TYPES: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "u256", "bool", "address", "signer", "vector",
];

struct MoveExtension;

impl zed::Extension for MoveExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // A `binary.path` under `lsp.move-language-server` in the user's settings is applied
        // by Zed itself, before this method is called.
        let env = worktree.shell_env();
        if let Some(command) = worktree.which(MOVE_ANALYZER) {
            return Ok(zed::Command {
                command,
                args: Vec::new(),
                env,
            });
        }
        if let Some(command) = worktree.which(SUI) {
            return Ok(zed::Command {
                command,
                args: vec!["analyzer".to_string()],
                env,
            });
        }
        Err(SERVER_NOT_FOUND.to_string())
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        // move-analyzer reads these once, at startup. Without them it turns off inlay hints
        // and auto-imports, so send the same defaults as the official VS Code extension.
        // Zed merges `lsp.move-language-server.initialization_options` from the user's
        // settings over this object.
        Ok(Some(json!({
            "lintLevel": "default",
            "autoImports": true,
            "inlayHintsType": true,
            "inlayHintsParam": true,
        })))
    }

    fn label_for_completion(
        &self,
        _language_server_id: &LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        let label_details = completion.label_details.as_ref();
        completion_label(
            completion.kind?,
            &completion.label,
            label_details
                .and_then(|details| details.detail.as_deref())
                .or(completion.detail.as_deref()),
            label_details.and_then(|details| details.description.as_deref()),
        )
    }
}

/// Builds the label of a move-analyzer completion item.
///
/// The name is styled like the matching Move syntax and is the only part used for filtering.
/// Its highlight must be a capture name from `languages/move/highlights.scm`, or Zed leaves it
/// unstyled.
/// The signature or type, and the detail (the function a call resolves to, or the `use` an
/// auto-import adds), follow it; Zed shows that part in a muted color.
fn completion_label(
    kind: CompletionKind,
    label: &str,
    detail: Option<&str>,
    description: Option<&str>,
) -> Option<CodeLabel> {
    let detail = detail.map(str::trim).filter(|detail| !detail.is_empty());
    let description = description
        .map(str::trim)
        .filter(|description| !description.is_empty());

    let (name, highlight, mut suffix) = match kind {
        // Calls are labeled `name()` or `name!()` (macros) and described by their
        // signature, e.g. `fun <T>(T, address): bool`. Builtins come without parentheses.
        CompletionKind::Function | CompletionKind::Method => {
            let name = label.strip_suffix("()").unwrap_or(label);
            let signature = match description.and_then(|sig| sig.strip_prefix("fun")) {
                Some(signature) => signature.trim_start(),
                None if name.len() < label.len() => "()",
                None => "",
            };
            (name, "function", signature.to_string())
        }
        // Struct fields after `.`, described by their type.
        CompletionKind::Field => (
            label,
            "property",
            description.map(|ty| format!(": {ty}")).unwrap_or_default(),
        ),
        // Datatypes are labeled `Name`, or `Name{..}` / `Name(..)` when the completion
        // packs a value.
        CompletionKind::Struct | CompletionKind::Enum | CompletionKind::EnumMember => {
            let (name, fields) = label.split_at(label.find(['{', '(']).unwrap_or(label.len()));
            let highlight = if matches!(kind, CompletionKind::EnumMember) {
                "variant"
            } else {
                "type"
            };
            (name, highlight, fields.to_string())
        }
        CompletionKind::Constant => (label, "constant", String::new()),
        // Modules, and named addresses such as `sui` or `std`.
        CompletionKind::Module | CompletionKind::Unit => (label, "namespace", String::new()),
        CompletionKind::TypeParameter => (label, "type", String::new()),
        CompletionKind::Keyword | CompletionKind::Operator => {
            let highlight = if PRIMITIVE_TYPES.contains(&label) {
                "type.builtin"
            } else {
                "keyword"
            };
            (label, highlight, String::new())
        }
        // Snippets and plain-text matches look right with Zed's default rendering.
        _ => return None,
    };
    if name.is_empty() {
        return None;
    }

    if let Some(detail) = detail {
        suffix.push(' ');
        suffix.push_str(detail);
    }
    let mut spans = vec![CodeLabelSpan::literal(name, Some(highlight.to_string()))];
    if !suffix.is_empty() {
        spans.push(CodeLabelSpan::literal(suffix, None));
    }
    Some(CodeLabel {
        code: String::new(),
        spans,
        filter_range: (0..name.len()).into(),
    })
}

zed::register_extension!(MoveExtension);

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the label's text, its filter text, and the highlight of its name.
    fn render(label: &CodeLabel) -> (String, String, Option<String>) {
        let text: String = label
            .spans
            .iter()
            .map(|span| match span {
                CodeLabelSpan::Literal(literal) => literal.text.as_str(),
                CodeLabelSpan::CodeRange(_) => panic!("labels are built from literals only"),
            })
            .collect();
        let filter =
            text[label.filter_range.start as usize..label.filter_range.end as usize].to_string();
        let highlight = match &label.spans[0] {
            CodeLabelSpan::Literal(literal) => literal.highlight_name.clone(),
            CodeLabelSpan::CodeRange(_) => None,
        };
        (text, filter, highlight)
    }

    fn rendered(
        kind: CompletionKind,
        label: &str,
        detail: Option<&str>,
        description: Option<&str>,
    ) -> (String, String, Option<String>) {
        render(&completion_label(kind, label, detail, description).expect("a label"))
    }

    #[test]
    fn function_call() {
        assert_eq!(
            rendered(
                CompletionKind::Method,
                "transfer()",
                Some(" (transfer::transfer)"),
                Some("fun <T>(T, address)"),
            ),
            (
                "transfer<T>(T, address) (transfer::transfer)".to_string(),
                "transfer".to_string(),
                Some("function".to_string()),
            )
        );
    }

    /// A `coin.` completion as sent by `sui analyzer` (Sui 1.85).
    #[test]
    fn method_call_from_sui_analyzer() {
        let (text, filter, _) = rendered(
            CompletionKind::Method,
            "value()",
            Some(" (sui::coin::value)"),
            Some("fun <T>(&Coin): u64"),
        );
        assert_eq!(text, "value<T>(&Coin): u64 (sui::coin::value)");
        assert_eq!(filter, "value");
    }

    #[test]
    fn function_without_type_parameters() {
        let (text, filter, _) = rendered(
            CompletionKind::Method,
            "value()",
            None,
            Some("fun (&Balance<T>): u64"),
        );
        assert_eq!(text, "value(&Balance<T>): u64");
        assert_eq!(filter, "value");
    }

    #[test]
    fn macro_call() {
        let (text, filter, _) = rendered(
            CompletionKind::Method,
            "do!()",
            Some(" (vector::do)"),
            Some("fun <$T>(vector<$T>, |$T| -> ())"),
        );
        assert_eq!(text, "do!<$T>(vector<$T>, |$T| -> ()) (vector::do)");
        assert_eq!(filter, "do!");
    }

    #[test]
    fn auto_imported_function() {
        let (text, filter, _) = rendered(
            CompletionKind::Method,
            "new()",
            Some("(use sui::object)"),
            Some("fun (&mut TxContext): UID"),
        );
        assert_eq!(text, "new(&mut TxContext): UID (use sui::object)");
        assert_eq!(filter, "new");
    }

    #[test]
    fn call_without_signature() {
        let (text, filter, _) = rendered(CompletionKind::Method, "length()", None, None);
        assert_eq!(text, "length()");
        assert_eq!(filter, "length");
    }

    #[test]
    fn builtin_function() {
        let (text, filter, highlight) = rendered(CompletionKind::Function, "assert", None, None);
        assert_eq!(text, "assert");
        assert_eq!(filter, "assert");
        assert_eq!(highlight.as_deref(), Some("function"));
    }

    #[test]
    fn field() {
        assert_eq!(
            rendered(CompletionKind::Field, "balance", None, Some("Balance<SUI>")),
            (
                "balance: Balance<SUI>".to_string(),
                "balance".to_string(),
                Some("property".to_string()),
            )
        );
    }

    #[test]
    fn struct_pack() {
        let (text, filter, highlight) = rendered(CompletionKind::Struct, "Wallet{..}", None, None);
        assert_eq!(text, "Wallet{..}");
        assert_eq!(filter, "Wallet");
        assert_eq!(highlight.as_deref(), Some("type"));
    }

    #[test]
    fn positional_variant() {
        let (text, filter, highlight) =
            rendered(CompletionKind::EnumMember, "Some(..)", None, None);
        assert_eq!(text, "Some(..)");
        assert_eq!(filter, "Some");
        assert_eq!(highlight.as_deref(), Some("variant"));
    }

    #[test]
    fn auto_imported_struct() {
        let (text, filter, _) = rendered(
            CompletionKind::Struct,
            "Coin",
            Some("(use sui::coin::Coin)"),
            None,
        );
        assert_eq!(text, "Coin (use sui::coin::Coin)");
        assert_eq!(filter, "Coin");
    }

    #[test]
    fn primitive_type_and_keyword() {
        let (_, _, highlight) = rendered(CompletionKind::Keyword, "u64", None, None);
        assert_eq!(highlight.as_deref(), Some("type.builtin"));
        let (_, _, highlight) = rendered(CompletionKind::Keyword, "public", None, None);
        assert_eq!(highlight.as_deref(), Some("keyword"));
    }

    /// Zed styles a label's name only if its highlight is a capture in the Move highlights query.
    #[test]
    fn highlights_are_captures_of_the_highlights_query() {
        let query = include_str!("../languages/move/highlights.scm");
        let captures: Vec<&str> = query
            .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '@')))
            .filter_map(|token| token.strip_prefix('@'))
            .collect();
        let samples = [
            (CompletionKind::Method, "transfer()"),
            (CompletionKind::Field, "balance"),
            (CompletionKind::Struct, "Coin"),
            (CompletionKind::EnumMember, "Some(..)"),
            (CompletionKind::Constant, "EEmpty"),
            (CompletionKind::Module, "coin"),
            (CompletionKind::Unit, "sui"),
            (CompletionKind::TypeParameter, "T"),
            (CompletionKind::Keyword, "u64"),
            (CompletionKind::Keyword, "public"),
        ];
        for (kind, label) in samples {
            let (_, _, highlight) = rendered(kind, label, None, None);
            let highlight = highlight.expect("a highlighted name");
            assert!(
                captures.contains(&highlight.as_str()),
                "`@{highlight}` is not a capture in highlights.scm"
            );
        }
    }

    #[test]
    fn default_rendering_for_snippets_and_text() {
        assert!(completion_label(CompletionKind::Snippet, "init", None, None).is_none());
        assert!(completion_label(CompletionKind::Text, "foo", None, None).is_none());
    }
}
