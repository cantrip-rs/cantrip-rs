use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        prevention::all_to_target_this_turn,
        "{1}{W}, {T}: Prevent all damage that would be dealt to target creature with power 5 or greater this turn.",
    )
    .targets(&[targets::CREATURE_WITH_POWER_5_OR_GREATER])],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent all damage that would be dealt to target creature with power 5 or greater this turn.",
    )],
    ..oracle::GODTOUCHER
};
