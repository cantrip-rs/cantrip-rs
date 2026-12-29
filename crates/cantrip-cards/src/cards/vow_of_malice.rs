use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

const TEXT: &str = "Enchanted creature gets +2/+2, has intimidate, and can't attack you or planeswalkers you control.";

/// "Enchanted creature can't attack you or planeswalkers you control" (CR 508.1c, 303.4) as a `CardDef::attack_rules` entry: false
/// for the enchanted creature attacking the Aura's controller or a planeswalker they control. A rule of the Aura's, no ability of
/// the creature (CR 113.1a).
fn enchanted_creature_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    !(q.obj(asker.source).attached_to == Some(attacker) && statics::attacks_you_or_your_planeswalker(q, asker, at))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_intimidate, TEXT),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, TEXT).continues(),
    ],
    attack_rules: &[enchanted_creature_cant_attack_you],
    enchant: Some(targets::CREATURE),
    ..oracle::VOW_OF_MALICE
};
