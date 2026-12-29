use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this artifact enters, it deals 2 damage to any target." "{T}: Add one mana of any color."
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::damage_first_target::<2>, "When this artifact enters, it deals 2 damage to any target.")
            .targets(&[targets::ANY]),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::METEORITE
};
