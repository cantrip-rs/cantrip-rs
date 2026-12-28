use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to one target creature can't be blocked this turn" may be activated with no target (the ruling); one already blocked
/// stays blocked (CR 509.1h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{T}").and(discard_cards(1)),
            effects::target_creature_cant_be_blocked_this_turn,
            "{T}, Discard a card: Up to one target creature can't be blocked this turn.",
        )
        .targets(&[targets::CREATURE.between(0, 1)]),
        triggered(
            triggers::THIS_BECOMES_UNTAPPED,
            |g, item| effects::may_pay_to_draw(g, item, cost("{2}")),
            "Whenever this artifact becomes untapped, you may pay {2}. If you do, draw a card.",
        ),
    ],
    ..oracle::KEY_TO_THE_CITY
};
