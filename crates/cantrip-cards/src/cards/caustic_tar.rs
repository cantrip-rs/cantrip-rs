use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Target player loses 3 life.\"",
    )],
    delayed: &[ability(TAP, effects::target_player_loses_life::<3>, "{T}: Target player loses 3 life.").targets(&[targets::PLAYER])],
    enchant: Some(targets::LAND),
    ..oracle::CAUSTIC_TAR
};
