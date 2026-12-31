use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0, targets};
use cantrip_oracle as oracle;

/// "Target nontoken permanent" (CR 115.1, 111.1): any permanent, lands included, that is no token.
fn nontoken_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && !q.obj(id).token)
}

/// "Exile target nontoken permanent, then return it to the battlefield under its owner's control."
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nontoken_permanent)], exile_and_return_target_0),
    ..oracle::FLICKER
};
