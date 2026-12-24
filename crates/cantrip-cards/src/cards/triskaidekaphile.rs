use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you have exactly thirteen cards in your hand" (CR 603.4): an intervening "if", checked when the upkeep begins and again
/// as the ability resolves. Exactly thirteen, not thirteen or more: twelve and fourteen do not win.
fn you_have_exactly_thirteen_cards_in_hand(q: &dyn Query, me: &Asker) -> bool {
    q.state().zone(Zone::hand(me.controller)).len() == 13
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_win_the_game,
            "At the beginning of your upkeep, if you have exactly thirteen cards in your hand, you win the game.",
        )
        .condition(you_have_exactly_thirteen_cards_in_hand),
        ability(cost("{3}{U}"), |g, item| effects::draw(g, item, 1), "{3}{U}: Draw a card."),
    ],
    // "You have no maximum hand size." (CR 402.2.)
    play_rules: &[PlayRule::MaximumHandSize(None)],
    ..oracle::TRISKAIDEKAPHILE
};
