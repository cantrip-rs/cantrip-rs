use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put an indestructible counter on another target creature you control. Draw a card if that creature's power is 2 or less"
/// (CR 122.1, 608.2b, 608.2h): a target no longer legal leaves nothing done, no card drawn; the power is checked as it resolves.
fn put_an_indestructible_counter_then_draw_if_its_power_is_two_or_less(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Indestructible, 1);
    g.end_sentence();
    if g.chars(creature).power.unwrap_or(0) <= 2 {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_an_indestructible_counter_then_draw_if_its_power_is_two_or_less,
        "When this creature enters, put an indestructible counter on another target creature you control. Draw a card if that creature's power is 2 or less.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::EAGLE_OF_DELIVERANCE
};
