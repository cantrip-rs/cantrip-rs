use cantrip_api::*;
use cantrip_mechanics::triggers::YOU_CAST_A_SPELL;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell, add {R} and put a +1/+1 counter on The Vision and Scarlet Witch." (CR 603.2, 106.4, 122.1): a
/// triggered ability that uses the stack, not a mana ability (CR 605.1b), so the red mana is added when it resolves and empties
/// as steps and phases end, unlike Birgi, God of Storytelling's, which lasts until end of turn. The counter goes on the
/// Vision only if it is still the object that was on the battlefield (CR 400.7), which `add_counters_together` checks.
fn add_r_and_a_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 1);
    g.add_counters_together(&[(item.object, CounterKind::PlusOne, 1)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_CAST_A_SPELL,
        add_r_and_a_counter_on_this,
        "Whenever you cast a spell, add {R} and put a +1/+1 counter on The Vision and Scarlet Witch.",
    )],
    ..oracle::THE_VISION_AND_SCARLET_WITCH
};
