use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: This creature deals damage equal to its power to target opponent." (CR 120.3, 608.2h, 102.2): its power read as the
/// ability resolves; an opponent no longer in the game (or not an opponent, CR 608.2b) is dealt nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::this_deals_damage_equal_to_its_power_to_first_target, "{T}: This creature deals damage equal to its power to target opponent.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::SIFS_SPEARMASTER
};
