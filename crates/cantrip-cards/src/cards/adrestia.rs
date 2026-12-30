use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If an Assassin crewed it this turn" (CR 603.4, 702.122c): a creature that was an Assassin as it was tapped to crew, whatever it is
/// now and wherever it has gone, and none that has become one since (the rulings). It is a fact of the turn, so it can't have stopped
/// being true as the ability resolves. "Assassin" is read through the words of this card's text (CR 612.2).
fn an_assassin_crewed_it(q: &dyn Query, asker: &Asker) -> bool {
    let assassin = q.words(asker.source).subtype(Subtype::Assassin);
    q.history().crewers(asker.source).any(|crewer| crewer.chars(q).has_subtype(assassin))
}

/// "Draw a card. Adrestia becomes an Assassin in addition to its other types until end of turn" (CR 121.1, 205.1b): both only if the
/// condition held.
fn draw_and_become_an_assassin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card(g, item)?;
    effects::becomes_subtype_until_end_of_turn(g, item.object, item.object, Subtype::Assassin);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            draw_and_become_an_assassin,
            "Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card. Adrestia becomes an Assassin in addition to its other types until end of turn.",
        )
        .condition(an_assassin_crewed_it),
        crew(1, "Crew 1"),
    ],
    ..oracle::ADRESTIA
};
