use cantrip_api::*;
use cantrip_mechanics::attach::{equip, equipped_creature_cant_be_blocked};
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::ENCHANTED_CREATURE_DEALT_DAMAGE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever equipped creature is dealt damage, destroy it." (CR 603.2c, 701.8a): the matcher reads what the source is
        // attached to, so it is the equipped creature too, once for what is dealt to it at one time.
        triggered(ENCHANTED_CREATURE_DEALT_DAMAGE, effects::destroy_subject, "Whenever equipped creature is dealt damage, destroy it."),
        equip(mana("{3}"), "Equip {3}"),
    ],
    block_rules: &[equipped_creature_cant_be_blocked],
    ..oracle::HOT_SOUP
};
