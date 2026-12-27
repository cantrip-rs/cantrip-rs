use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, threshold};
use cantrip_oracle as oracle;

/// "Threshold — As long as there are seven or more cards in your graveyard, all creatures able to block enchanted creature do so" (CR
/// 207.2c, 509.1c): the graveyard is the Aura's controller's, counted as blockers are declared. The requirement is the Aura's, not an
/// ability of the creature.
fn threshold_creatures_able_to_block_do_so(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    threshold(q, q.controller(source)) && attach::creatures_able_to_block_enchanted_creature_do_so(q, source, blocker, attacker)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2.")],
    block_requirements: &[threshold_creatures_able_to_block_do_so],
    ..oracle::SETONS_DESIRE
};
