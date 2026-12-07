use cantrip_api::*;
use cantrip_mechanics::{protection, targets};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on up to one target creature and draw a card." (CR 122.1, 121.1.) One sentence, so both are one
/// instruction. With no target chosen the card is still drawn (the 2021-03-19 ruling). A chosen target is the ability's
/// only one, so if it has become illegal by resolution (gone, even as the creature sacrificed for the cost, or now
/// protected) the ability does not resolve and nothing is drawn (CR 608.2b, the same ruling): the engine decides that
/// before this runs, so `creature` is `None` here only when none was chosen.
fn counter_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = targets::object(g, item, 0);
    instruction(g, |g| {
        if let Some(creature) = creature {
            g.add_counters(creature, CounterKind::MinusOne, 1);
        }
        g.draw(item.controller, 1);
    });
    Ok(())
}

/// "Proliferate." (CR 701.34a): the ability's controller chooses any number of permanents and players with a counter.
fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

/// "Protection from Humans" (CR 702.16a): the subtype Human, read as a subtype of the source.
pub static CARD: CardDef = CardDef {
    statics: &[protection::from_subtype::<{ Subtype::Human as u16 }>("Protection from Humans")],
    abilities: &[
        ability(
            life(1).and(sacrifice(1, targets::filters::another_creature)),
            counter_and_draw,
            "Pay 1 life, Sacrifice another creature: Put a -1/-1 counter on up to one target creature and draw a card.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(
            cost("{B}{B}").and(discard_cards(1)),
            proliferate,
            "{B}{B}, Discard a card: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
        ),
    ],
    ..oracle::YAWGMOTH_THRAN_PHYSICIAN
};
