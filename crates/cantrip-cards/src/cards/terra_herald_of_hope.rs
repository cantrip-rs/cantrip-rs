use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost} to return target creature card with power 3 or less from your graveyard to the battlefield tapped?",
    "When you do, return target creature card with power 3 or less from your graveyard to the battlefield tapped",
    "Pay {cost}",
    "Don't pay",
);

/// "Trance — At the beginning of combat on your turn, mill two cards. Terra gains flying until end of turn." (CR 701.17a, 611.2c)
fn trance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 2);
    g.end_sentence();
    effects::this_gains_flying(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            trance,
            "Trance — At the beginning of combat on your turn, mill two cards. Terra gains flying until end of turn.",
        ),
        // "Whenever Terra deals combat damage to a player, you may pay {2}. When you do, ..." (CR 510.2, 118.12, 603.12)
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{2}"), &PAY),
            "Whenever Terra deals combat damage to a player, you may pay {2}. When you do, return target creature card with power 3 or less from your graveyard to the battlefield tapped.",
        ),
    ],
    delayed: &[delayed_trigger(
        effects::return_first_target_to_battlefield_tapped,
        "When you do, return target creature card with power 3 or less from your graveyard to the battlefield tapped.",
    )
    .targets(&[target(targets::creature_card_with_power_at_most_in_your_graveyard::<3>)])],
    ..oracle::TERRA_HERALD_OF_HOPE
};
