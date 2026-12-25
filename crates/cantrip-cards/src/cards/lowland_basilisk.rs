use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever this creature deals damage to a creature, destroy that creature at end of combat." (CR 603.2, 603.7c): the damage
    // trigger fires for combat damage or not, with the creature damaged as its subject; the end-of-combat destroy is the shared
    // delayed ability that Abomination prints too.
    abilities: &[triggered(when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_a_creature), delayed::destroy_that_creature_at_end_of_combat, "Whenever this creature deals damage to a creature, destroy that creature at end of combat.")],
    delayed: &[delayed::DESTROY_THAT_CREATURE_AT_END_OF_COMBAT],
    ..oracle::LOWLAND_BASILISK
};
