use cantrip_api::*;
use cantrip_mechanics::{effects, hand, select, triggers};
use cantrip_oracle as oracle;

/// "You may put a creature card with mana value equal to the number of charge counters on this artifact from your hand onto
/// the battlefield." (CR 608.2d, 608.2h, 202.3): the counters are counted as this resolves, of a Vial that has left as it
/// last was (the ruling); an {X} in a hand is 0 (the ruling). Putting it there is no casting.
fn put_a_creature_of_that_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let charge = g.obj(item.object).counters(CounterKind::Charge) as u32;
    let rule = select::creature_cards(select::up_to(1)).with(select::mana_value_exactly(charge));
    hand::may_put_up_to_onto_battlefield(g, item.controller, item.object, rule)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Charge as usize }>,
            "At the beginning of your upkeep, you may put a charge counter on this artifact.",
        ),
        ability(
            TAP,
            put_a_creature_of_that_mana_value,
            "{T}: You may put a creature card with mana value equal to the number of charge counters on this artifact from your hand onto the battlefield.",
        ),
    ],
    ..oracle::AETHER_VIAL
};
