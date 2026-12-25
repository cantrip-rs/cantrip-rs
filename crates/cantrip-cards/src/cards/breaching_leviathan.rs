use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "If you cast it from your hand" (CR 603.4): an intervening-if, asked as the trigger goes on the stack and again as it
/// resolves. The creature was cast by the player it enters under the control of, from that player's own hand
/// (`history::you_cast_it_from_your_hand`).
fn cast_it_from_your_hand(q: &dyn Query, asker: &Asker) -> bool {
    history::you_cast_it_from_your_hand(q, asker.source, asker.controller)
}

/// "Tap all nonblue creatures. Those creatures don't untap during their controllers' next untap steps." (CR 701.26a, 611.2a):
/// every nonblue creature on the battlefield, whoever controls it, is tapped, and each is held through its own controller's
/// next untap step.
fn tap_nonblue_creatures_keep_them_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blue = g.words(item.object).color(Color::Blue);
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).colors.has(blue))
        .collect();
    effects::tap_these_and_keep_them_tapped(g, item, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        tap_nonblue_creatures_keep_them_tapped,
        "When this creature enters, if you cast it from your hand, tap all nonblue creatures. Those creatures don't untap during their controllers' next untap steps.",
    )
    .condition(cast_it_from_your_hand)],
    ..oracle::BREACHING_LEVIATHAN
};
