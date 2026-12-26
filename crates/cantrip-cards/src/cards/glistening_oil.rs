use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::have_infect, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put a -1/-1 counter on enchanted creature" (CR 122.6): the creature this Aura is attached to
/// as the ability resolves, whoever controls it, or was attached to as it left the battlefield (CR 608.2h). A creature that is gone
/// gets nothing.
fn put_minus_one_counter_on_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to {
        g.add_counters(creature, CounterKind::MinusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, put_minus_one_counter_on_enchanted_creature, "At the beginning of your upkeep, put a -1/-1 counter on enchanted creature."),
        triggered(triggers::THIS_DIES, effects::return_what_it_became_to_hand, "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, have_infect, "Enchanted creature has infect.")],
    ..oracle::GLISTENING_OIL
};
