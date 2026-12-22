use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::{effects, statics, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "The monarch" (CR 726.1), whoever that is as the game is read; nobody while there is no monarch (CR 726.5), and then the
/// creature's control is not changed.
fn the_monarch(q: &dyn LayerQuery, _: ObjectId) -> Option<PlayerId> {
    q.state().seats().find(|&p| q.state().player(p).monarch)
}

/// "Enchanted creature ... can't attack you" (CR 508.1c): the Aura's controller, never a planeswalker they control.
fn enchanted_creature_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    at != Target::Player(asker.controller) || q.attached_to(asker.source) != Some(attacker)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When this Aura enters, you become the monarch.")],
    statics: &[
        control_given_to(attached_object, the_monarch, "The monarch controls enchanted creature."),
        static_ability(
            Layer::Ability,
            attached_object,
            statics::attacks_each_combat_if_able,
            "Enchanted creature attacks each combat if able and can't attack you.",
        ),
    ],
    attack_rules: &[enchanted_creature_cant_attack_you],
    ..oracle::FEALTY_TO_THE_REALM
};
