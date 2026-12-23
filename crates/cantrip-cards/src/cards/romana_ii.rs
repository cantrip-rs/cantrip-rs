use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Target token that entered this turn" (CR 115.1, 111.1): any token on the battlefield, whoever controls it and whatever it is, that
/// was put there this turn.
fn token_that_entered_this_turn(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).token && q.history().entered_this_turn(id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        copy::create_tapped_token_copy_of_target,
        "{1}, {T}: Create a tapped token that's a copy of target token that entered this turn.",
    )
    .targets(&[target(token_that_entered_this_turn)])],
    ..oracle::ROMANA_II
};
