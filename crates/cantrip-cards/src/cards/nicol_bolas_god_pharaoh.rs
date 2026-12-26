use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, players, select, targets};
use cantrip_oracle as oracle;

/// "+2: Target opponent exiles cards from the top of their library until they exile a nonland card. Until end of turn, you may cast
/// that card without paying its mana cost." (CR 406.2, 118.9): at the time it could normally be cast, whether or not Nicol Bolas is
/// still there (the rulings).
fn plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let found = library::exile_until_any_nonland(g, opponent, None);
    g.end_sentence();
    if let Some(card) = found {
        g.allow_play(card, item.controller, PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "+1: Each opponent exiles two cards from their hand." (CR 101.4): chosen in turn order, exiled together; a hand of two or fewer goes
/// whole (the ruling).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let hand = g.state().zone(Zone::hand(opponent)).to_vec();
        chosen.extend(choose::select(g, opponent, item.object, Purpose::Exile, hand, select::cards(select::as_many_as_can(2)))?);
        Ok(())
    })?;
    g.exile_all(&chosen);
    Ok(())
}

/// "−12: Exile each nonland permanent your opponents control." (CR 406.2): all at once.
fn minus_twelve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> =
        g.state().opponents(item.controller).flat_map(|opponent| g.permanents_of(opponent)).filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.exile_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            plus_two,
            "+2: Target opponent exiles cards from the top of their library until they exile a nonland card. Until end of turn, you may cast that card without paying its mana cost.",
        )
        .targets(&[targets::OPPONENT]),
        ability(loyalty(1), plus_one, "+1: Each opponent exiles two cards from their hand."),
        ability(
            loyalty(-4),
            effects::damage_first_target::<7>,
            "\u{2212}4: Nicol Bolas deals 7 damage to target opponent, creature an opponent controls, or planeswalker an opponent controls.",
        )
        .targets(&[targets::OPPONENT_OR_THEIR_CREATURE_OR_PLANESWALKER]),
        ability(loyalty(-12), minus_twelve, "\u{2212}12: Exile each nonland permanent your opponents control."),
    ],
    ..oracle::NICOL_BOLAS_GOD_PHARAOH
};
