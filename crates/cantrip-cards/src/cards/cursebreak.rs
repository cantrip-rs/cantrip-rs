use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target enchantment. You gain 2 life." (CR 115.1, 119.3, 701.8): the life is gained if the spell resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ENCHANTMENT], effects::destroy_first_target_and_gain_life::<2>),
    ..oracle::CURSEBREAK
};
