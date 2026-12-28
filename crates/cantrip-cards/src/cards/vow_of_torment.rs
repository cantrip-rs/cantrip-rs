use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature ... can't attack you or planeswalkers you control" (CR 508.1c): "you" is the Aura's controller, whoever
/// controls the creature, and the rule is the Aura's, no ability of the creature.
fn enchanted_creature_cant_attack_you_or_your_planeswalkers(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    q.attached_to(asker.source) != Some(attacker) || !statics::attacks_you_or_your_planeswalker(q, asker, at)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_menace, "Enchanted creature gets +2/+2 and has menace."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2 and has menace.").continues(),
    ],
    attack_rules: &[enchanted_creature_cant_attack_you_or_your_planeswalkers],
    ..oracle::VOW_OF_TORMENT
};
