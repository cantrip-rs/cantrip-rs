use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "{2}{U}, {T}: Each opponent mills cards equal to the number of cards in their hand." (CR 701.17a): each count is the
/// opponent's hand as the ability resolves (CR 608.2h), and the opponents mill together.
fn each_opponent_mills_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut mills = Vec::new();
    for opponent in g.state().opponents(item.controller).collect::<Vec<_>>() {
        mills.push((opponent, cards_in_hand(g, opponent) as u32));
    }
    g.mill_together(&mills);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Players have no maximum hand size" (CR 402.2): every player's is none.
    play_rules: &[PlayRule::MaximumHandSizeOf(|_, _, _| true, |_, _| None)],
    abilities: &[
        ability(
            cost("{X}{X}, {T}"),
            |g, item| {
                effects::each_player_draws_that_many(g, item.x);
                Ok(())
            },
            "{X}{X}, {T}: Each player draws X cards.",
        ),
        ability(cost("{2}{U}, {T}"), each_opponent_mills_their_hand, "{2}{U}, {T}: Each opponent mills cards equal to the number of cards in their hand."),
    ],
    ..oracle::FOLIO_OF_FANCIES
};
