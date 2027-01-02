use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, creatures_you_control, effects, tokens};
use cantrip_oracle as oracle;

/// Whether some opponent of `you` has more of `count` than you (CR 102.2). Each comparison is made as it comes in the
/// text, as the spell resolves: nothing is remembered from an earlier one.
fn an_opponent_has_more(g: &dyn Game, you: PlayerId, count: fn(&dyn Query, PlayerId) -> i64) -> bool {
    let mine = count(g, you);
    g.state().opponents(you).any(|opponent| count(g, opponent) > mine)
}

fn life(q: &dyn Query, player: PlayerId) -> i64 {
    q.state().player(player).life as i64
}

/// "If an opponent has more life than you, you gain 4 life. If an opponent controls more creatures than you, create two
/// 1/1 white Human creature tokens. If an opponent has more cards in hand than you, draw a card." (CR 608.2c).
fn catch_up_in_life_creatures_and_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if an_opponent_has_more(g, you, life) {
        effects::gain_life(g, item, 4)?;
    }
    g.end_sentence();
    if an_opponent_has_more(g, you, |q, p| creatures_you_control(q, p) as i64) {
        tokens::create(g, you, &tokens::HUMAN, 2)?;
    }
    g.end_sentence();
    if an_opponent_has_more(g, you, |q, p| cards_in_hand(q, p) as i64) {
        effects::draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], catch_up_in_life_creatures_and_cards), ..oracle::SUNSET_REVELRY };
