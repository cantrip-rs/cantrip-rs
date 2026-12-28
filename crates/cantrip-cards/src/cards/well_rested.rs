use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on it, then you gain 2 life and draw a card." (CR 608.2c): the instructions in order, "it" the
/// creature, "you" its controller.
fn counters_life_and_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 2);
    g.end_sentence();
    g.gain_life(item.controller, 2);
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        counters_life_and_a_card,
        "Whenever this creature becomes untapped, put two +1/+1 counters on it, then you gain 2 life and draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature becomes untapped, put two +1/+1 counters on it, then you gain 2 life and draw a card. This ability triggers only once each turn.\"",
    )],
    ..oracle::WELL_RESTED
};
