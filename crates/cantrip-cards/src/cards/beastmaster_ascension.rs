use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS;
use cantrip_oracle as oracle;

const PUT_COUNTER: Question = Question::new("QuestCounter", "put a quest counter on it?", "", "Put a counter", "Don't");

/// "Whenever a creature you control attacks, you may put a quest counter on this enchantment" (CR 508.3a, 603.2c): one
/// trigger for each attacking creature (the ruling). The counter goes on this enchantment only while it is still the object
/// that triggered (CR 400.7); the core puts nothing on one that has left.
fn quest_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_COUNTER))? {
        g.add_counters(item.object, CounterKind::Quest, 1);
    }
    Ok(())
}

/// "As long as this enchantment has seven or more quest counters on it, creatures you control get +5/+5" (CR 604.2, 613.4c):
/// `your_creatures`, while the source holds seven quest counters or more.
fn your_creatures_while_seven_quest_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(source).counters(CounterKind::Quest) >= 7 && your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ATTACKS,
        quest_counter,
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
