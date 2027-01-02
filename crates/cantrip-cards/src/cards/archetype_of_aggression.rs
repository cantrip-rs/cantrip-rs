use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creatures your opponents control lose trample and can't have or gain trample" (CR 113.11, 613.1f): whatever gives them trample
/// gives none while this is there, whichever is older, and what a spell or ability would give them meanwhile they never have.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures, statics::have_trample, "Creatures you control have trample."),
        static_ability(
            Layer::Ability,
            statics::your_opponents_creatures,
            statics::lose_trample,
            "Creatures your opponents control lose trample and can't have or gain trample.",
        )
        .cant_have(Keywords::of(&[Keyword::Trample])),
    ],
    ..oracle::ARCHETYPE_OF_AGGRESSION
};
