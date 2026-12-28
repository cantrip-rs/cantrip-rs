use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile target attacking creature." (CR 506.4, 701.13a) and, when cycled, "exile up to two target attacking creatures."
/// (CR 115.1): the cycling trigger takes zero to two attacking creatures, and the ones still attacking when it resolves
/// are exiled together (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], effects::exile_first_target),
    abilities: &[
        triggers::cycling(mana("{5}{G}{W}{U}"), "Cycling {5}{G}{W}{U} ({5}{G}{W}{U}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::exile_targets, "When you cycle this card, exile up to two target attacking creatures.")
            .targets(&[up_to(2, targets::attacking_creature_filter)]),
    ],
    ..oracle::RESOUNDING_SILENCE
};
