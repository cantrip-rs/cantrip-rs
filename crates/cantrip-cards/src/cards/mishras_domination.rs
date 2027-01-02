use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "As long as you control enchanted creature" (CR 613.1b, 611.3a): the creature this Aura is attached to, while the Aura's controller
/// controls it, as the layers settle control (layer 2) before this static's effect is applied (layer 7c).
fn enchanted_creature_you_control(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far) && view.controller(affected) == view.controller(source)
}

/// "Otherwise, it can't block." (CR 509.1b): the enchanted creature is not among the blockers the Aura's controller allows while that
/// player does not control it. A block rule answers whether `blocker` may block `attacker`; this one says nothing about other creatures.
fn enchanted_creature_you_control_can_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _attacker: ObjectId) -> bool {
    q.obj(source).attached_to != Some(blocker) || q.controller(blocker) == q.controller(source)
}

/// "Enchant creature" (CR 303.4a). "As long as you control enchanted creature, it gets +2/+2. Otherwise, it can't block." (CR 613.4c,
/// 509.1b): the +2/+2 applies while the Aura's controller controls the creature, and the creature may not block while they don't.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        enchanted_creature_you_control,
        statics::plus_pt::<2, 2>,
        "As long as you control enchanted creature, it gets +2/+2.",
    )],
    block_rules: &[enchanted_creature_you_control_can_block],
    ..oracle::MISHRAS_DOMINATION
};
