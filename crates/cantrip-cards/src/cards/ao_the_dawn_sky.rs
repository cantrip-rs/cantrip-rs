use cantrip_api::*;
use cantrip_mechanics::effects::counters_on_each;
use cantrip_mechanics::library;
use cantrip_mechanics::targets::{is_creature_or_vehicle, is_nonland_permanent_card};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "A nonland permanent card" (CR 110.4, 205.2a), judged on the card in the library, where an {X} in its cost counts as 0
/// (CR 202.3e), which `mana_value` already says.
fn eligible(q: &dyn Query, card: ObjectId) -> bool {
    is_nonland_permanent_card(&q.chars(card))
}

/// Mode 1: "Look at the top seven cards of your library. Put any number of nonland permanent cards with total mana value 4 or
/// less from among them onto the battlefield. Put the rest on the bottom of your library in a random order." The cards chosen
/// enter together (CR 110.2a); a library of fewer than seven shows what it has (CR 609.3).
fn look_for_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_onto_battlefield(
        g,
        item.controller,
        item.object,
        7,
        7,
        "nonland permanent card with total mana value 4 or less",
        eligible,
        Some(4),
        false,
        library::Rest::BottomRandom,
    )?;
    Ok(())
}

/// Mode 2: "Put two +1/+1 counters on each permanent you control that's a creature or Vehicle." (CR 122.1, 608.2): on the
/// permanents its controller controls as it resolves that are a creature or a Vehicle (CR 301.7), all at once (CR 101.4).
fn two_counters_on_each_creature_or_vehicle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| is_creature_or_vehicle(&g.chars(id))).collect();
    counters_on_each(g, &permanents, CounterKind::PlusOne, 2);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(look_for_permanents, "Look at the top seven cards of your library. Put any number of nonland permanent cards with total mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
    mode(two_counters_on_each_creature_or_vehicle, "Put two +1/+1 counters on each permanent you control that's a creature or Vehicle."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_DIES,
        &MODAL,
        "When Ao dies, choose one \u{2014} Look at the top seven cards of your library. Put any number of nonland permanent cards with total mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order; or put two +1/+1 counters on each permanent you control that's a creature or Vehicle.",
    )],
    ..oracle::AO_THE_DAWN_SKY
};
