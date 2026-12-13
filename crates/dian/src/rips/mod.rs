use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::notes::NoteKind;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RipsRequest {
    pub usuarios: Vec<Value>,
}

#[derive(Debug, Clone, Copy)]
pub struct RipsNote<'a> {
    pub kind: NoteKind,
    pub number: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct RipsTransaction<'a> {
    pub obligated: &'a str,
    pub invoice: &'a str,
    pub note: Option<RipsNote<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Transaction<'a> {
    num_documento_id_obligado: &'a str,
    num_factura: &'a str,
    tipo_nota: Option<&'static str>,
    num_nota: Option<&'a str>,
    usuarios: &'a [Value],
}

#[must_use]
pub fn render_rips(transaction: &RipsTransaction, request: &RipsRequest) -> String {
    let transaction = Transaction {
        num_documento_id_obligado: transaction.obligated,
        num_factura: transaction.invoice,
        tipo_nota: transaction.note.map(|note| match note.kind {
            NoteKind::Credit => "NC",
            NoteKind::Debit => "ND",
        }),
        num_nota: transaction.note.map(|note| note.number),
        usuarios: &request.usuarios,
    };
    serde_json::to_string(&transaction).unwrap_or_default()
}
