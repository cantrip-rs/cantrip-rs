use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creatures your opponents control lose flying and can't have or gain flying" (CR 113.11, 613.1f): whatever gives them flying gives
/// none while this is there, whichever is older, and what a spell or ability would give them meanwhile they never have.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures, statics::have_flying, "Creatures you control have flying."),
        static_ability(
            Layer::Ability,
            statics::your_opponents_creatures,
            statics::lose_flying,
            "Creatures your opponents control lose flying and can't have or gain flying.",
        )
        .cant_have(Keywords::of(&[Keyword::Flying])),
    ],
    ..oracle::ARCHETYPE_OF_IMAGINATION
};
