use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, targets};
use cantrip_oracle as oracle;

/// "+1: Discard your hand, then exile the top three cards of your library. Until end of turn, you may play cards exiled this way."
fn discard_and_exile_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.discard_hand(item.controller);
    library::exile_top_play_this_turn(g, item.controller, 3);
    Ok(())
}

/// "−9: Search your graveyard and library for any number of red instant and/or sorcery cards, exile them, then shuffle. You may cast
/// them this turn. Add six {R}." One choice over both zones (CR 701.23); a search an effect forbids still reaches the graveyard, and the
/// library is shuffled whether or not anything was found. The cards cost what they cost.
fn search_exile_and_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let red = g.words(item.object).color(Color::Red);
    let mut cards: Vec<ObjectId> = Vec::new();
    if g.may_search(you, you) {
        cards.extend(g.state().zone(Zone::library(you)).iter().rev());
        g.searched(you, you);
    }
    cards.extend(g.state().graveyard_cards(you));
    let rule = select::cards(select::ANY_NUMBER).with(select::of_color(red)).with(select::INSTANT_OR_SORCERY);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, cards, rule)?;
    let exiled = g.exile_all(&chosen);
    g.shuffle(you);
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    g.add_mana(you, Mana::R, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), discard_and_exile_three, "+1: Discard your hand, then exile the top three cards of your library. Until end of turn, you may play cards exiled this way."),
        ability(loyalty(1), effects::damage_first_target::<2>, "+1: Chandra deals 2 damage to any target.").targets(&[targets::ANY]),
        ability(
            loyalty(-9),
            search_exile_and_mana,
            "\u{2212}9: Search your graveyard and library for any number of red instant and/or sorcery cards, exile them, then shuffle. You may cast them this turn. Add six {R}.",
        )
        .produces_mana(),
    ],
    ..oracle::CHANDRA_HEART_OF_FIRE
};
