use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(TAP),
            effects::destroy_all_artifacts_creatures_and_enchantments,
            "{1}, {T}: Destroy all artifacts, creatures, and enchantments.",
        ),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::NEVINYRRALS_DISK
};
