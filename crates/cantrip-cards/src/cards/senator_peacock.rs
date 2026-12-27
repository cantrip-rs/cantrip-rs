use cantrip_api::*;
use cantrip_mechanics::statics::{self, grant_delayed_ability};
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

const ARTIFACTS_ARE_CLUES: &str =
    "Artifacts you control are Clues in addition to their other types and have \"{2}, Sacrifice this artifact: Draw a card.\"";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Clue) }>),
        effects::target_creature_cant_be_blocked_this_turn,
        "Whenever you sacrifice a Clue, target creature can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE])],
    delayed: &[ability(cost("{2}").and(SACRIFICE_THIS), effects::draw_a_card, "{2}, Sacrifice this artifact: Draw a card.")],
    statics: &[
        // Layer 4 (CR 613.1d, 205.3g): the artifacts keep every type and ability they have; a Clue token has the ability twice.
        static_ability(Layer::Type, statics::your_artifacts, statics::also_a::<{ lands::sub(Subtype::Clue) }>, ARTIFACTS_ARE_CLUES),
        // CR 613.6: the effect that began in layer 4 applies to the same artifacts in layer 6.
        static_ability(Layer::Ability, statics::itself, grant_delayed_ability, ARTIFACTS_ARE_CLUES).continues(),
    ],
    ..oracle::SENATOR_PEACOCK
};
