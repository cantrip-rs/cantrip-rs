use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creatures your opponents control lose hexproof and can't have or gain hexproof" (CR 113.11, 613.1f): whatever gives them
/// hexproof gives none while this is there, whichever is older, and what a spell or ability would give them meanwhile they never have.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, statics::your_creatures, statics::have_hexproof, "Creatures you control have hexproof."),
        static_ability(
            Layer::Ability,
            statics::your_opponents_creatures,
            statics::lose_hexproof,
            "Creatures your opponents control lose hexproof and can't have or gain hexproof.",
        )
        .cant_have(Keywords::of(&[Keyword::Hexproof])),
    ],
    ..oracle::ARCHETYPE_OF_ENDURANCE
};
