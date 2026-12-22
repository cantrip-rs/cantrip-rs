use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS;
use cantrip_oracle as oracle;

/// "As long as this enchantment has seven or more quest counters on it, creatures you control get +5/+5" (CR 604.2, 613.4c):
/// `your_creatures`, while the source holds seven quest counters or more.
fn your_creatures_while_seven_quest_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(source).counters(CounterKind::Quest) >= 7 && your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ATTACKS,
        effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
        "Whenever a creature you control attacks, you may put a quest counter on this enchantment.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_while_seven_quest_counters,
        plus_pt::<5, 5>,
        "As long as this enchantment has seven or more quest counters on it, creatures you control get +5/+5.",
    )],
    ..oracle::BEASTMASTER_ASCENSION
};
