use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::grant_delayed_ability, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        grant_delayed_ability,
        "Enchanted creature has \"{T}: Add one mana of any color.\"",
    )],
    ..oracle::KARAMETRAS_FAVOR
};
