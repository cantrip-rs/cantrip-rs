use cantrip_api::*;
use cantrip_mechanics::effects::gain_life_equal_to_subject_toughness;
use cantrip_mechanics::{populate, triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "Whenever another creature you control enters, you gain life equal to that creature's toughness" (CR 603.6a, 119.3): the
/// entering creature is the trigger's subject, and its toughness is read as the ability resolves (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
            gain_life_equal_to_subject_toughness,
            "Whenever another creature you control enters, you gain life equal to that creature's toughness.",
        ),
        ability(
            cost("{1}{G}{W}, {T}"),
            populate::populate,
            "{1}{G}{W}, {T}: Populate. (Create a token that's a copy of a creature token you control.)",
        ),
    ],
    ..oracle::TROSTANI_SELESNYAS_VOICE
};
