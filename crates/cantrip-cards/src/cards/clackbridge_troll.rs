use cantrip_api::*;
use cantrip_mechanics::{players, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target opponent creates three 0/1 white Goat creature tokens." (CR 111.2, 608.2b)
fn three_goats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, opponent, &tokens::GOAT, 3)?;
    Ok(())
}

/// "Any opponent may sacrifice a creature of their choice. If a player does, tap this creature, you gain 3 life, and you draw a
/// card." (CR 118.12, 608.2c): once, however many creatures were sacrificed (ruling 2019-10-04). A Troll that has left is not
/// tapped; the life and the card are still yours.
fn opponents_may_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = players::any_opponent_may_sacrifice_a_creature(g, item)?;
    g.end_sentence();
    if sacrificed {
        if targets::permanent(g, item.object) {
            g.tap(item.object);
        }
        g.gain_life(item.controller, 3);
        g.draw(item.controller, 1);
    }
    Ok(())
}

/// Trample and haste are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, three_goats, "When this creature enters, target opponent creates three 0/1 white Goat creature tokens.")
            .targets(&[targets::OPPONENT]),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            opponents_may_sacrifice,
            "At the beginning of combat on your turn, any opponent may sacrifice a creature of their choice. If a player does, tap this creature, you gain 3 life, and you draw a card.",
        ),
    ],
    ..oracle::CLACKBRIDGE_TROLL
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOAT];
