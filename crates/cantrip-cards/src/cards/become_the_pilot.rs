use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant noncommander creature" (CR 303.4a, 903.3): a creature that is no commander.
fn noncommander_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.obj(id).commander)
}

/// "can't be blocked unless it's attacking its owner or a permanent its owner controls." (CR 509.1b): a block rule, which answers
/// whether `blocker` may block `attacker`, and refuses only for the enchanted creature. A permanent it attacks is asked who controls it,
/// not who defends it: a battle is controlled by another player than its protector (CR 310.9, 508.5).
fn blocked_only_if_attacking_its_owner(q: &dyn Query, source: ObjectId, _blocker: ObjectId, attacker: ObjectId) -> bool {
    let owner = q.obj(attacker).owner;
    q.attached_to(source) != Some(attacker)
        || q.state().attackers.iter().any(|a| {
            a.id == attacker
                && (a.target == Target::Player(owner)
                    || matches!(a.target, Target::Object(permanent) if q.controller(permanent) == owner))
        })
}

/// "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e), and "Enchanted creature gets +2/+2"
/// (CR 613.4c, layer 7c), each for as long as the Aura is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(target(noncommander_creature)),
    statics: &[
        control_changing(attached_object, "You control enchanted creature."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
    ],
    block_rules: &[blocked_only_if_attacking_its_owner],
    ..oracle::BECOME_THE_PILOT
};
