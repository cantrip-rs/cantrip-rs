use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::venture_into_the_dungeon, "When this Aura enters, venture into the dungeon.")],
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::grant_delayed_ability, "Enchanted land has \"{T}: Add {G}{G}.\"")],
    delayed: &[mana_ability(TAP, add_n(Mana::G, 2), "{T}: Add {G}{G}.")],
    ..oracle::FIND_THE_PATH
};
