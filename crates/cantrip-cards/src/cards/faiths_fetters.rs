use cantrip_api::*;
use cantrip_mechanics::{attach::{attached_to_it, enchanted_creature_cant_attack, enchanted_creature_cant_block}, effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "its activated abilities can't be activated unless they're mana abilities" (CR 602.5, 605.1a): the enchanted permanent's mana
/// abilities stay open; every other activated ability of it is barred while this Aura is attached.
fn enchanted_permanent_cant_activate_except_mana(q: &dyn Query, asker: &Asker, _: PlayerId, source: ObjectId, def: &ActivatedDef) -> bool {
    def.is_mana_ability() || !attached_to_it(q, asker, source)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    abilities: &[triggered(THIS_ENTERS, effects::gain_life_amount::<4>, "When this Aura enters, you gain 4 life.")],
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block],
    activation_rules: &[enchanted_permanent_cant_activate_except_mana],
    ..oracle::FAITHS_FETTERS
};
