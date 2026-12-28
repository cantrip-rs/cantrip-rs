use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, targets};
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each Shrine you control": enchantments with the subtype Shrine, this one
/// included; only the generic mana is reduced, never the {W} (the rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{W}"),
        effects::tap_targets,
        "{5}{W}: Tap target creature. This ability costs {1} less to activate for each Shrine you control.",
    )
    .targets(&[targets::CREATURE])
    .cost_change(cost_reduction::ability_cheaper_per_subtype_you_control::<{ lands::sub(Subtype::Shrine) }>)],
    ..oracle::SANCTUM_OF_TRANQUIL_LIGHT
};
