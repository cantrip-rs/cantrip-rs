use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURE_EXILED_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{T}: This artifact deals 1 damage to target Spirit creature. If that creature would die this turn, exile it instead." (CR 120.3,
/// 614.1a, 700.4): the grant is the card's own, so it is listed first among its `granted_replacements`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_target_exile_if_it_would_die::<1>, "{T}: This artifact deals 1 damage to target Spirit creature. If that creature would die this turn, exile it instead.")
        .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Spirit) }>)])],
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If that creature would die this turn, exile it instead.")],
    ..oracle::NINE_RINGED_BO
};
