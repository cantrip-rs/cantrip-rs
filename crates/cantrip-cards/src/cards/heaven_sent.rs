use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "This Saga deals 1 damage to each opponent. Then if an opponent has 0 or less life, draw seven cards. Otherwise, exile this Saga and
/// you may cast it this turn." No state-based action is performed in between (CR 704.4), so a player at 0 is still an opponent here. The
/// permission is for the card this exiles (CR 400.7): a Saga that has left the battlefield is not exiled.
fn last_chapter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::damage_each_opponent(g, item, 1);
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    if opponents.into_iter().any(|opponent| g.state().player(opponent).life <= 0) {
        g.draw(you, 7);
    } else if targets::permanent(g, item.object) {
        for card in g.exile_all(&[item.object]) {
            g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, investigate, "I \u{2014} Investigate."),
        chapter(2, investigate, "II \u{2014} Investigate."),
        chapter(3, last_chapter, "III \u{2014} This Saga deals 1 damage to each opponent. Then if an opponent has 0 or less life, draw seven cards. Otherwise, exile this Saga and you may cast it this turn."),
    ],
    ..oracle::HEAVEN_SENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
