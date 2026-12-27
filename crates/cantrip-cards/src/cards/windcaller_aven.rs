use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card, target creature gains flying until end of turn." (CR 611.2a, 702.29a): the target is chosen as the
/// trigger goes on the stack, and nothing is gained if it is no longer a legal target as the trigger resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{U}"), "Cycling {U} ({U}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
            "When you cycle this card, target creature gains flying until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::WINDCALLER_AVEN
};
