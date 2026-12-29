use cantrip_api::*;
use cantrip_mechanics::{attach, double, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Double the number of +1/+1 counters on it. Then if it has power 10 or greater, draw a card." (CR 701.10e, 608.2c): the
/// power is read once the counters are on; a creature that has left has its power as it last existed (CR 608.2h).
fn double_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::counters(g, &[item.object], CounterKind::PlusOne);
    g.end_sentence();
    if targets::power_or_last_known(g, item.object) >= 10 {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        attach::plus_one_counter_on_enchanted_creature,
        "When this Aura enters, put a +1/+1 counter on enchanted creature.",
    )],
    delayed: &[triggered(
        triggers::THIS_ATTACKS,
        double_then_draw,
        "Whenever this creature attacks, double the number of +1/+1 counters on it. Then if it has power 10 or greater, draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        cantrip_mechanics::statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature attacks, double the number of +1/+1 counters on it. Then if it has power 10 or greater, draw a card.\"",
    )],
    ..oracle::LEVEL_UP
};
