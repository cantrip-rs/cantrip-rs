use cantrip_api::*;
use cantrip_mechanics::{history, populate, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you cast it from your hand" (CR 603.4, 601.2a, 109.5), asked as the trigger triggers and again as it resolves: the ability's
/// controller cast the spell this permanent was, from their own hand (`history::you_cast_it_from_your_hand`). A Scion put onto the
/// battlefield without being cast (Ephemerate returning it) does nothing.
fn you_cast_it_from_your_hand(q: &dyn Query, asker: &Asker) -> bool {
    history::you_cast_it_from_your_hand(q, asker.source, asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        populate::create_a_bird_then_populate,
        "When this creature enters, if you cast it from your hand, create a 1/1 white Bird creature token with flying, then populate.",
    )
    .condition(you_cast_it_from_your_hand)],
    ..oracle::SCION_OF_VITU_GHAZI
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
