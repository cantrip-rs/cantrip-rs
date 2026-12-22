use cantrip_api::*;
use cantrip_mechanics::exile_target_until_leaves_effect;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::typecycling;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        typecycling::ability(Subtype::Plains, mana("{2}"), "Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)"),
    ],
    ..oracle::ALABASTER_HOST_INTERCESSOR
};
