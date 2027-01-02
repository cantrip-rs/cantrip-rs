use cantrip_api::*;
use cantrip_mechanics::{choose, replacements, select};
use cantrip_oracle as oracle;

/// "Return a card from your graveyard to your hand instead. If you can't, you lose the game." (CR 614.1a, 121.6): you choose the card as
/// each draw is replaced; with none to choose, or with the card not put into the hand (the ruling), you lose (CR 104.3e).
fn return_a_card_or_lose(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let you = asker.controller;
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let Ok(chosen) = choose::select(g, you, asker.source, Purpose::ReturnToHand, cards, select::cards(select::as_many_as_can(1))) else {
        return Vec::new();
    };
    let returned = g.return_to_hand(&chosen);
    if !returned.iter().any(|&card| g.obj(card).zone == Zone::hand(you)) {
        g.lose_game(you);
    }
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    replacements: &[
        replacement(
            ReplacementKind::Draw,
            replacements::you_would_draw_a_card,
            replacements::instead_of_drawing,
            "If you would draw a card, return a card from your graveyard to your hand instead. If you can't, you lose the game.",
        )
        .then(return_a_card_or_lose),
        replacement(
            ReplacementKind::ZoneChange,
            replacements::card_would_be_put_into_your_graveyard,
            replacements::exile_instead_apply,
            "If a card would be put into your graveyard from anywhere, exile that card instead.",
        ),
    ],
    ..oracle::FORBIDDEN_CRYPT
};
