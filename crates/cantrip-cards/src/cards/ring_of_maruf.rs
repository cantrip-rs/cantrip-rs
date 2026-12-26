use cantrip_api::*;
use cantrip_mechanics::{choose, replacements, select};
use cantrip_oracle as oracle;

/// "... instead put a card you own from outside the game into your hand" (CR 400.11b, 614.6): the player puts one of the cards
/// they own outside the game into their hand if there is one.
fn from_outside_the_game(g: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    let _ = put_card_from_outside_the_game(g, asker);
    Vec::new()
}

fn put_card_from_outside_the_game(g: &mut dyn Game, asker: &Asker) -> Result<(), Suspend> {
    let outside = g.outside_the_game(asker.controller);
    let chosen = choose::select(
        g,
        asker.controller,
        asker.source,
        Purpose::PutIntoHand,
        outside,
        select::Selection::new(select::Count::AsManyAsCan(1)),
    )?;
    g.bring_into_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}").and(TAP).and(EXILE_THIS),
        replacements::make_replacement_this_turn,
        "{5}, {T}, Exile this artifact: The next time you would draw a card this turn, instead put a card you own from outside the game into your hand.",
    )],
    granted_replacements: &[replacements::next_draw_this_turn_instead("instead put a card you own from outside the game into your hand")
    .then(from_outside_the_game)
    .text("The next time you would draw a card this turn, instead put a card you own from outside the game into your hand.")],
    ..oracle::RING_OF_MAR_F
};
