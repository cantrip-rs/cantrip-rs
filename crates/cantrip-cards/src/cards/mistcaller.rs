use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        replacements::make_replacement_this_turn,
        "Sacrifice this creature: Until end of turn, if a nontoken creature would enter and it wasn't cast, exile it instead.",
    )],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        replacements::uncast_nontoken_creature_would_enter,
        replacements::exiled_instead_of_entering,
        "exiles a nontoken creature that wasn't cast",
    )
    .text("Until end of turn, if a nontoken creature would enter and it wasn't cast, exile it instead.")],
    ..oracle::MISTCALLER
};
