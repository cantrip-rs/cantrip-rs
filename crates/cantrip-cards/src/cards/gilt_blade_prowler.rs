use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "{1}, {T}, Pay 1 life: Draw a card. Activate only if you've discarded a card this turn." (CR 602.5b, 119.4, 121.1): the ability can
/// be activated only once the player activating it has discarded a card this turn (`history::cards_discarded_this_turn`), whether or not
/// this creature was there to see it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP).and(life(1)),
        |g, item| effects::draw(g, item, 1),
        "{1}, {T}, Pay 1 life: Draw a card. Activate only if you've discarded a card this turn.",
    )
    .condition(|q, asker| history::cards_discarded_this_turn(q, asker.controller) > 0)],
    ..oracle::GILT_BLADE_PROWLER
};
