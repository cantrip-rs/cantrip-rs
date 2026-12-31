use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}").and(SACRIFICE_THIS),
        effects::gain_control_untap_haste_until_end_of_turn,
        "{2}{R}, Sacrifice this creature: Gain control of target creature with power 3 or less until end of turn. Untap that creature. It gains haste until end of turn. Activate only as a sorcery.",
    )
    .targets(&[target(targets::creature_with_power_at_most::<3>)])
    .sorcery_speed()],
    ..oracle::SMELT_WARD_IGNUS
};
