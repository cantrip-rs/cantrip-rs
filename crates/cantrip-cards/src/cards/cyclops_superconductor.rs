use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyForDamage", "pay {cost} to deal damage equal to {subject}'s power to any target?", "", "Pay {cost}", "Don't pay");

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        triggered(
            triggers::THIS_DIES,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, Cost::pay_energy(3), &PAY),
            "When this creature dies, you may pay {E}{E}{E}. When you do, this creature deals damage equal to its power to any target.",
        ),
    ],
    // Its power is the one it last had on the battlefield (CR 113.7a, 608.2h).
    delayed: &[delayed_trigger(
        effects::this_deals_damage_equal_to_its_power_to_first_target,
        "When you do, this creature deals damage equal to its power to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::CYCLOPS_SUPERCONDUCTOR
};
