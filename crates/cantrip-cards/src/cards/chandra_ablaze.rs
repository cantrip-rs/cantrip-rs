use cantrip_api::*;
use cantrip_mechanics::{choose, choose_from_hand, damage_target, effects, hand, targets};
use cantrip_oracle as oracle;

/// "+1: Discard a card. If a red card is discarded this way, Chandra deals 4 damage to any target." (CR 701.9a): the color is the
/// discarded card's own, "red" read through Chandra's words (CR 612.2); one Library of Leng put on the library unrevealed has none (CR
/// 701.9c). An empty hand discards nothing, so nothing is dealt.
fn discard_for_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose_from_hand(g, item.controller, item.object, 1)?;
    let discarded = g.discard_together(&chosen);
    let red = g.words(item.object).color(Color::Red);
    if discarded.iter().any(|&card| hand::discarded_chars(&*g, card).is_some_and(|chars| chars.colors.has(red))) {
        damage_target(g, item, 0, 4);
    }
    Ok(())
}

/// "−2: Each player discards their hand, then draws three cards." (CR 101.4, 701.9): every hand goes before anyone draws.
fn wheel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_discards_their_hand(g, item)?;
    effects::each_player_draws::<3>(g, item)
}

/// "−7: Cast any number of red instant and/or sorcery cards from your graveyard without paying their mana costs." (CR 608.2g,
/// 118.9): cast as the ability resolves, one after another in the order chosen. "Cards": the card in the graveyard is judged, so
/// one that is red and an instant or sorcery there.
fn cast_from_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let red = g.words(item.object).color(Color::Red);
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| {
            let chars = g.chars(card);
            chars.colors.has(red) && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery))
        })
        .collect();
    choose::cast_up_to_among(
        g,
        you,
        item.object,
        Purpose::CastFree,
        &cards,
        usize::MAX,
        CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() },
        |_, _, _| true,
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), discard_for_damage, "+1: Discard a card. If a red card is discarded this way, Chandra deals 4 damage to any target.").targets(&[targets::ANY]),
        ability(loyalty(-2), wheel, "\u{2212}2: Each player discards their hand, then draws three cards."),
        ability(loyalty(-7), cast_from_graveyard, "\u{2212}7: Cast any number of red instant and/or sorcery cards from your graveyard without paying their mana costs."),
    ],
    ..oracle::CHANDRA_ABLAZE
};
