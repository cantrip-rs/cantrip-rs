use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// "This creature blocks each combat if able" and "Enchanted creature ... blocks each combat if able" (CR 509.1c): one requirement
/// on the creature it is or enchants, obeyed by blocking any one attacker; a creature that can block none need not.
fn itself_or_enchanted_creature_blocks(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> bool {
    blocker == source || q.attached_to(source) == Some(blocker)
}

/// Bestow {4}{G} (CR 702.103): as an Aura, the enchanted creature gets +4/+1 (CR 613.4c).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::SPIRESPINE);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<4, 1>, "Enchanted creature gets +4/+1.")],
    blocks_each_combat: &[itself_or_enchanted_creature_blocks],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{4}{G}"),
    ..oracle::SPIRESPINE
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
