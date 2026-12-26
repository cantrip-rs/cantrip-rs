use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, statics, targets};
use cantrip_oracle as oracle;

/// "Nicol Bolas has all loyalty abilities of all other planeswalkers on the battlefield." (CR 113.10, 613.1f): whoever controls
/// them, and their loyalty abilities alone; in them the other planeswalker's name means Nicol Bolas (the rulings, CR 201.5).
fn has_the_others_loyalty_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::grant_loyalty_abilities_of_permanents(view, chars, |id| id != source, |c| c.is(CardType::Planeswalker));
}

/// "+1: You draw a card. Each opponent exiles a card from their hand or a permanent they control." (CR 101.4): each opponent in turn
/// order chooses a permanent or a card in hand - a hidden card is told to the others only as a card - and all are exiled together.
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let mut theirs = g.state().zone(Zone::hand(opponent)).to_vec();
        theirs.extend(g.permanents_of(opponent));
        chosen.extend(choose::select(g, opponent, item.object, Purpose::Exile, theirs, select::cards(select::as_many_as_can(1)))?);
        Ok(())
    })?;
    g.exile_all(&chosen);
    Ok(())
}

/// "−8: Each opponent who doesn't control a legendary creature or planeswalker loses the game." (CR 104.3e): "legendary" is said of
/// both, as CR 205.4e spells the phrase out ("a legendary creature or a legendary planeswalker") and Mox Amber's ruling of 2018-04-27
/// reads it, so a planeswalker that is not legendary saves nobody. Those who lose do so together.
fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losers: Vec<PlayerId> = g
        .state()
        .opponents(item.controller)
        .filter(|&opponent| {
            !g.permanents_of(opponent).into_iter().any(|id| {
                let chars = g.chars(id);
                chars.supertypes.legendary && (chars.is(CardType::Creature) || chars.is(CardType::Planeswalker))
            })
        })
        .collect();
    g.lose_game_together(&losers);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        has_the_others_loyalty_abilities,
        "Nicol Bolas has all loyalty abilities of all other planeswalkers on the battlefield.",
    )],
    abilities: &[
        ability(loyalty(1), plus_one, "+1: You draw a card. Each opponent exiles a card from their hand or a permanent they control."),
        ability(loyalty(-3), effects::destroy_first_target, "\u{2212}3: Destroy target creature or planeswalker.").targets(&[targets::CREATURE_OR_PLANESWALKER]),
        ability(loyalty(-8), minus_eight, "\u{2212}8: Each opponent who doesn't control a legendary creature or planeswalker loses the game."),
    ],
    ..oracle::NICOL_BOLAS_DRAGON_GOD
};
