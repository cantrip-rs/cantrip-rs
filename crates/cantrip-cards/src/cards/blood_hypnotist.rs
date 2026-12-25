use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice one or more Blood tokens" (CR 701.21a, 603.10a): a Blood token of this player's that a sacrifice moved
/// from the battlefield, read as it was when it left, so a Blood token sacrificed as a cost (its own ability sacrifices it) counts.
/// One trigger for all of them sacrificed together (CR 603.2c), which the card's `.once_per_batch()` gives.
fn you_sacrifice_a_blood_token(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let sacrificed = triggers::sacrificed_by(q, me.controller, event)?;
    if q.obj(sacrificed).token && q.chars(sacrificed).has_subtype(Subtype::Blood) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 604.1, 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_blood_token),
        effects::first_target_cant_block_this_turn,
        "Whenever you sacrifice one or more Blood tokens, target creature can't block this turn. This ability triggers only once each turn.",
    )
    .targets(&[targets::CREATURE])
    .once_per_batch()
    .triggers_each_turn(1)],
    ..oracle::BLOOD_HYPNOTIST
};
