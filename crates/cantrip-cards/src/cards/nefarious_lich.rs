use cantrip_api::*;
use cantrip_mechanics::{choose, effects, prevention, replacements, select, triggers};
use cantrip_oracle as oracle;

/// "Exile that many cards from your graveyard instead. If you can't, you lose the game." (CR 614.1a, 614.6): for all of the damage of one
/// event together, chosen by the player and exiled as the rest of that damage is dealt; with too few cards all of them are exiled, and
/// the game is lost once the event has happened (CR 104.3e). A card on its way already, exiled for other damage of the event, is none.
fn exile_that_many_or_lose(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let you = asker.controller;
    let owed = prevention::that_much(damage);
    let moving = g.state().moving_together.borrow().clone();
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|card| !moving.contains(card)).collect();
    let short = count_u32(cards.len()) < owed;
    let chosen = if count_u32(cards.len()) <= owed {
        cards
    } else {
        choose::select(g, you, asker.source, Purpose::Exile, cards, select::cards(select::exactly(owed))).unwrap_or_default()
    };
    let mut instead: Vec<Together> = chosen.into_iter().map(|card| Together::Exile { card }).collect();
    if short {
        instead.push(Together::LoseGame { player: you });
    }
    instead
}

pub static CARD: CardDef = CardDef {
    replacements: &[
        replacement(
            ReplacementKind::Damage,
            replacements::damage_to_you,
            replacements::damage_is_not_dealt,
            "If damage would be dealt to you, exile that many cards from your graveyard instead. If you can't, you lose the game.",
        )
        .then(exile_that_many_or_lose),
        replacements::DRAW_INSTEAD_OF_GAINING_LIFE,
    ],
    abilities: &[triggered(triggers::THIS_LEAVES, effects::you_lose_the_game, "When this enchantment leaves the battlefield, you lose the game.")],
    ..oracle::NEFARIOUS_LICH
};
