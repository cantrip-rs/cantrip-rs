use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "can't attack you or planeswalkers you control" (CR 508.1d): a rule of the Aura's, judged by its controller as "you".
fn enchanted_creature_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    !attach::attached_to_it(q, asker, attacker) || !statics::attacks_you_or_your_planeswalker(q, asker, at)
}

const TEXT: &str = "Enchanted creature gets +2/+2, has first strike, and can't attack you or planeswalkers you control.";

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        // First strike is layer 6, the +2/+2 is layer 7c, so the P/T part is the later part that continues (CR 613.6).
        static_ability(Layer::Ability, attach::attached_object, statics::have_first_strike, TEXT),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, TEXT).continues(),
    ],
    attack_rules: &[enchanted_creature_cant_attack_you],
    ..oracle::VOW_OF_LIGHTNING
};
