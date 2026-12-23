use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: This land deals 1 damage to each creature and each player.\"",
    )],
    delayed: &[ability(TAP, effects::damage_each_creature_and_player::<1>, "{T}: This land deals 1 damage to each creature and each player.")],
    enchant: Some(targets::LAND),
    ..oracle::NOXIOUS_FIELD
};
