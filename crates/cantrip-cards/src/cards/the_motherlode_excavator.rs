use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, nonbasic_lands_controlled, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question =
    Question::new("PayEnergyToExcavate", "pay {cost} to destroy a nonbasic land defending player controls?", "Their creatures without flying can't block this turn", "Pay {cost}", "Don't pay");

/// "You get an amount of {E} equal to the number of nonbasic lands that player controls." (CR 107.14, 205.4a, 608.2h)
fn energy_for_their_nonbasic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        let lands = nonbasic_lands_controlled(&*g, player);
        g.change_energy(item.controller, lands as i32);
    }
    Ok(())
}

/// "Target nonbasic land defending player controls" (CR 506.2, 508.5): the player The Motherlode is attacking, or was as it last attacked.
fn nonbasic_land_defending_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::nonbasic_land_filter(q, asker, t) && t.object().is_some_and(|land| q.defending_player(asker.source) == Some(q.controller(land)))
}

/// "Destroy target nonbasic land defending player controls, and creatures that player controls without flying can't block this turn." (CR
/// 701.8a, 509.1b, 611.2c): a rule about that player's creatures, those that come later this turn among them; an indestructible land
/// changes nothing of it.
fn destroy_the_land_and_ground_their_blockers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let defender = g.defending_player(item.object);
    effects::destroy_first_target(g, item)?;
    if let Some(player) = defender {
        g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            energy_for_their_nonbasic_lands,
            "When The Motherlode enters, choose target opponent. You get an amount of {E} (energy counters) equal to the number of nonbasic lands that player controls.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            triggers::THIS_ATTACKS,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, Cost::pay_energy(4), &PAY),
            "Whenever The Motherlode attacks, you may pay {E}{E}{E}{E}. When you do, destroy target nonbasic land defending player controls, and creatures that player controls without flying can't block this turn.",
        ),
    ],
    delayed: &[delayed_trigger(
        destroy_the_land_and_ground_their_blockers,
        "When you do, destroy target nonbasic land defending player controls, and creatures that player controls without flying can't block this turn.",
    )
    .targets(&[target(nonbasic_land_defending_player_controls)])],
    lasting_rules: &[LastingRule {
        text: "Creatures that player controls without flying can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: |q, asker, about, id| {
            lasting_rules::creatures_that_player_controls(q, asker, about, id) && lasting_rules::creatures_without_flying(q, asker, about, id)
        },
    }],
    ..oracle::THE_MOTHERLODE_EXCAVATOR
};
