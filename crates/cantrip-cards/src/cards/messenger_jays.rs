use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, triggers, vote};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature for each feather vote and draw a card for each quill vote. For each card drawn this
/// way, discard a card": any cards of the hand, once all are drawn, and as many as were really drawn, a card drawn in place of
/// another included (CR 614.6): the discard is no action on the card drawn, which CR 121.6c would leave out.
fn feather_and_quill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let [feather, quill] = vote::for_options::<2>(g, item, &CARD)?.map(|voters| count_u32(voters.len()));
    g.add_counters(item.object, CounterKind::PlusOne, feather as i32);
    let before = g.history().drawn(you);
    g.draw(you, quill);
    let drawn = g.history().drawn(you) - before;
    g.end_sentence();
    discard_chosen(g, you, item.object, count_u32(drawn))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        feather_and_quill,
        "Council's dilemma — When this creature enters, starting with you, each player votes for feather or quill. Put a +1/+1 counter on this creature for each feather vote and draw a card for each quill vote. For each card drawn this way, discard a card.",
    )],
    labels: &["feather", "quill"],
    ..oracle::MESSENGER_JAYS
};
