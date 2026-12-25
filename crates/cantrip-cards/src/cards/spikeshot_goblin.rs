use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}, {T}: This creature deals damage equal to its power to any target." (CR 120.3, 608.2h): the ability's source is this
/// creature, its power read as the ability resolves; a target no longer legal is dealt nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}").and(TAP), effects::this_deals_damage_equal_to_its_power_to_first_target, "{R}, {T}: This creature deals damage equal to its power to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::SPIKESHOT_GOBLIN
};
