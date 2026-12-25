use cantrip_api::*;
use cantrip_mechanics::triggers::ARTIFACT_YOU_CONTROL_ENTERS;
use cantrip_mechanics::{artifacts_you_control, effects, targets};
use cantrip_oracle as oracle;

const PAY_TO_DRAIN: Question = Question::new("Drain", "pay {cost} to drain 1?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, each opponent loses 1 life and you gain 1 life." (CR 608.2d, 118.12, 119.3) as the ability
/// resolves: its controller is asked whether to pay {1}, and the drain happens only if they did.
fn may_pay_to_drain_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_TO_DRAIN)? {
        effects::each_opponent_loses_1_life_you_gain_1(g, item)?;
    }
    Ok(())
}

/// "Activate only if you control two or more artifacts" (CR 602.5): the activation is offered only while its controller
/// controls two or more artifacts, counted as it is activated.
fn you_control_two_or_more_artifacts(q: &dyn Query, asker: &Asker) -> bool {
    artifacts_you_control(q, asker.controller) >= 2
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ARTIFACT_YOU_CONTROL_ENTERS,
            may_pay_to_drain_one,
            "Whenever an artifact you control enters, you may pay {1}. If you do, each opponent loses 1 life and you gain 1 life.",
        ),
        ability(
            cost("{1}{B}").and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{1}{B}, Sacrifice this enchantment: Destroy target creature. Activate only if you control two or more artifacts.",
        )
        .targets(&[targets::CREATURE])
        .condition(you_control_two_or_more_artifacts),
    ],
    ..oracle::UNDERHANDED_DESIGNS
};
