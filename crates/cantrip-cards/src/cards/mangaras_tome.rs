use cantrip_api::*;
use cantrip_mechanics::replacements::{instead_of_drawing, you_would_draw_a_card};
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "Search your library for five cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library" (CR
/// 701.23d, 406.3): no quality is stated, so five cards are taken, or the whole of a smaller library. The pile's order is
/// drawn as its cards are taken (`top_of_the_pile`), not here.
fn exile_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let five = library::search(g, you, you, item.object, SearchDestination::Exile, select::cards(select::as_many_as_can(5)))?;
    g.exile_face_down(&five, Some(g.linked(item)));
    g.shuffle(you);
    Ok(())
}

/// A replacement effect about the player, lasting the turn and used up by the one draw it replaces (CR 614.1a, 611.2).
fn replace_the_next_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None };
    g.add_player_effect(item.controller, item.object, rule, Duration::EndOfTurn);
    Ok(())
}

fn instead(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    instead_of_drawing(q, asker, proposal);
}

/// The piles this ability's linked one has exiled that still have cards: one for each time it resolved (Panharmonicon, Strionic
/// Resonator), each shuffled by itself. The cards of one resolution are those exiled with no spell or ability finishing its
/// resolution between them, which the history tells.
fn piles(q: &dyn Query, by: Linked) -> Vec<Vec<ObjectId>> {
    let cards = q.exiled_with(by);
    let (mut piles, mut pile) = (Vec::new(), Vec::new());
    for record in q.history().all() {
        match record.event {
            Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Exile) && cards.contains(&new) => pile.push(new),
            Event::Resolved { .. } if !pile.is_empty() => piles.push(std::mem::take(&mut pile)),
            _ => {}
        }
    }
    if !pile.is_empty() {
        piles.push(pile);
    }
    piles
}

/// "Instead put the top card of the exiled pile into its owner's hand" (CR 607.2a): nobody has seen the order of the shuffled
/// pile, so its top card is one of the cards left in it, at random. With none left the draw is still replaced, by nothing (the
/// ruling). Where several piles were exiled, "the exiled pile" is each of them, and the top card of each is put there (CR 607.3).
fn top_of_the_pile(g: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    let piles = piles(g, g.linked_to(asker));
    let tops: Vec<ObjectId> = piles.iter().map(|pile| pile[g.choose_at_random(pile.len())]).collect();
    g.return_to_hand(&tops);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_five,
            "When this artifact enters, search your library for five cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library.",
        ),
        ability(
            cost("{2}"),
            replace_the_next_draw,
            "{2}: The next time you would draw a card this turn, instead put the top card of the exiled pile into its owner's hand.",
        ),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::Draw,
        |q, asker, _, proposal| you_would_draw_a_card(q, asker, proposal),
        instead,
        "instead put the top card of the exiled pile into its owner's hand",
    )
    .once()
    .then(top_of_the_pile)
    .text("The next time you would draw a card this turn, instead put the top card of the exiled pile into its owner's hand.")],
    ..oracle::MANGARAS_TOME
};
