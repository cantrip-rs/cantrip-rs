use cantrip_api::*;
use cantrip_mechanics::replacements::{plus_one, tokens_under_your_control};
use cantrip_mechanics::tokens::TREASURE;
use cantrip_oracle as oracle;

/// "If you would create one or more Treasure tokens" (CR 614.1a): tokens you would create - the player who creates a token is
/// its owner and controller (CR 111.2) - that would be Treasures as created, a copy that is one as well (CR 707.2).
fn treasure_tokens_under_your_control(q: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    tokens_under_your_control(q, me, p)
        && matches!(p, Proposal::TokenCreation(t) if q.token_chars(t.token, t.copy).has_subtype(Subtype::Treasure))
}

/// "... instead create those tokens plus an additional Treasure token" (CR 614.1a): one Treasure more in the same event
/// (`replacements::plus_one`), the predefined Treasure (CR 111.10a).
fn plus_a_treasure(q: &dyn Query, me: &Asker, _: &TokenCreation) -> Vec<Plus> {
    vec![plus_one(q, me, &TREASURE)]
}

pub static CARD: CardDef = CardDef {
    replacements: &[plus_tokens(
        treasure_tokens_under_your_control,
        plus_a_treasure,
        "creates those tokens plus an additional Treasure token instead",
    )],
    ..oracle::XORN
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
