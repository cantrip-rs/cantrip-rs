use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You gain 6 life." (CR 119.3) "When you cycle this card, you may gain 2 life." (CR 702.29c): the ability triggers from
/// whatever zone the discarded card ends up in, once per cycling, and the player chooses whether to gain the life as it
/// resolves (CR 608.2d).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_amount::<6>),
    abilities: &[
        triggers::cycling(mana("{1}{W}"), "Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::may_gain_life_amount::<2>, "When you cycle this card, you may gain 2 life."),
    ],
    ..oracle::RENEWED_FAITH
};
