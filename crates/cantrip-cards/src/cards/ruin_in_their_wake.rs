use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, library, select};
use cantrip_oracle as oracle;

const ONTO_THE_BATTLEFIELD: Question =
    Question::new("PutOntoBattlefield", "put it onto the battlefield tapped?", "Otherwise, put it into your hand", "Battlefield", "Hand");

/// Whether `player` controls "a land named Wastes" (CR 201.2).
fn controls_a_land_named_wastes(g: &dyn Game, player: PlayerId) -> bool {
    let wastes = g.card_id(&super::wastes::CARD);
    g.permanents_of(player).into_iter().any(|p| g.chars(p).is(CardType::Land) && library::object_has_name(g, p, wastes))
}

/// "Search your library for a basic land card and reveal it. You may put that card onto the battlefield tapped if you control a land
/// named Wastes. Otherwise, put that card into your hand. Then shuffle." (CR 701.23, 608.2d): asked only with the land in play as the
/// spell resolves, and the hand is where the card goes whenever it does not go onto the battlefield.
fn find_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::Found, select::BASIC_LAND_CARD)?;
    g.reveal(you, &found);
    if let Some(&card) = found.first() {
        if controls_a_land_named_wastes(g, you) && effects::ask_may_enter(g, you, card, &[(card, you)], Purpose::Ask(&ONTO_THE_BATTLEFIELD))? {
            g.put_onto_battlefield(card, you, true)?;
        } else {
            library::put_found_into_hand(g, you, &found, true);
        }
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef { colors: devoid::COLORS, spell: spell(&[], find_a_basic_land), ..oracle::RUIN_IN_THEIR_WAKE };
