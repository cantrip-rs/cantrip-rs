use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_mechanics::triggers::of_subtype_you_control_enters;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "As long as this enchantment has five or more quest counters on it, creatures you control get +2/+0." (CR 604.2,
/// 613.4c)
fn your_creatures_while_five_quest_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(source).counters(CounterKind::Quest) >= 5 && your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, of_subtype_you_control_enters::<{ lands::sub(Subtype::Goblin) }>),
        effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
        "Whenever a Goblin you control enters, you may put a quest counter on this enchantment.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_while_five_quest_counters,
        plus_pt::<2, 0>,
        "As long as this enchantment has five or more quest counters on it, creatures you control get +2/+0.",
    )],
    ..oracle::QUEST_FOR_THE_GOBLIN_LORD
};
