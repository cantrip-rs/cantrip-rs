use cantrip_api::*;
use cantrip_mechanics::{choose, effects, prevention, replacements, select, triggers};
use cantrip_oracle as oracle;

/// "Exile that many cards from your graveyard instead. If you can't, you lose the game." (CR 614.1a, 120.4): for all of the damage of one
/// event together, chosen by the player; with too few cards all of them are exiled, and the game is lost (CR 104.3e).
fn exile_that_many_or_lose(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let you = asker.controller;
    let owed = prevention::that_much(damage);
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = if count_u32(cards.len()) <= owed {
        cards
    } else {
        let Ok(chosen) = choose::select(g, you, asker.source, Purpose::Exile, cards, select::cards(select::exactly(owed))) else { return Vec::new() };
        chosen
    };
    g.exile_all(&chosen);
    if count_u32(chosen.len()) < owed {
        g.lose_game(you);
    }
    Vec::new()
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
