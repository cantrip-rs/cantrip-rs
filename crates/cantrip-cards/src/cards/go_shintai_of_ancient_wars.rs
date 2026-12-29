use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost} to deal damage to a player or planeswalker?",
    "One damage for each Shrine you control",
    "Pay {cost}",
    "Don't pay",
);

/// "This creature deals X damage to target player or planeswalker, where X is the number of Shrines you control." (CR
/// 608.2h, 120.3): counted as the reflexive ability resolves.
fn damage_for_shrines(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let x = permanents_with_subtype_you_control(g, item.controller, shrine) as u32;
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{1}"), &PAY),
        "At the beginning of your end step, you may pay {1}. When you do, Go-Shintai of Ancient Wars deals X damage to target player or planeswalker, where X is the number of Shrines you control.",
    )],
    delayed: &[delayed_trigger(damage_for_shrines, "When you do, Go-Shintai of Ancient Wars deals X damage to target player or planeswalker, where X is the number of Shrines you control.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::GO_SHINTAI_OF_ANCIENT_WARS
};
