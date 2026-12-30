use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature and draw a card" (CR 122.1, 121.1): the creature the ability was granted to gets the counter
/// first, then its controller draws.
fn counter_on_this_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        cost("{2}").and(sacrifice(1, targets::filters::artifact)),
        counter_on_this_and_draw,
        "{2}, Sacrifice an artifact: Put a +1/+1 counter on this creature and draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"{2}, Sacrifice an artifact: Put a +1/+1 counter on this creature and draw a card.\"",
    )],
    ..oracle::CLAN_CRAFTER
};
