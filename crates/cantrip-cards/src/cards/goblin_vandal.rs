use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "You may pay {R}. If you do, destroy target artifact defending player controls and this creature assigns no combat damage this turn."
/// (CR 118.12, 608.2c, 701.8a): "if you do" is the payment, so a paid ability keeps the creature from assigning damage also when the
/// artifact survives (indestructible, regenerated).
fn pay_r_destroy_artifact_and_assign_no_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new(
        "PayDestroyArtifact",
        "pay {cost} to destroy the targeted artifact?",
        "",
        "Pay {cost}",
        "Decline",
    );
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{R}"), &QUESTION)? {
        instruction(g, |g| {
            g.destroy(artifact);
            g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfTurn);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
            pay_r_destroy_artifact_and_assign_no_damage,
            "Whenever this creature attacks and isn't blocked, you may pay {R}. If you do, destroy target artifact defending player controls and this creature assigns no combat damage this turn.",
        )
        .targets(&[targets::ARTIFACT_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::GOBLIN_VANDAL
};
