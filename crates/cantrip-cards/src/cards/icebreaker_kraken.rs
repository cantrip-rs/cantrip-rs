use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Artifacts and creatures target opponent controls" (CR 611.2c): asked as the rule is read, so it takes in those that arrive under
/// that player's control later (the ruling).
fn artifacts_and_creatures_they_control(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    (q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Creature)) && about.player() == Some(q.controller(id))
}

/// "... don't untap during that player's next untap step." (CR 502.3): nothing is tapped (the ruling).
fn dont_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Player(player), Duration::DuringNextUntapStepOf(player));
    Ok(())
}

fn snow_land(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Land) && chars.supertypes.snow
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_snow_lands],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            dont_untap,
            "When this creature enters, artifacts and creatures target opponent controls don't untap during that player's next untap step.",
        )
        .targets(&[targets::OPPONENT]),
        ability(return_to_hand(3, snow_land), effects::return_this_to_hand, "Return three snow lands you control to their owner's hand: Return this creature to its owner's hand."),
    ],
    lasting_rules: &[LastingRule {
        text: "Artifacts and creatures target opponent controls don't untap during that player's next untap step.",
        rule: LastingRuleKind::DoesntUntap,
        applies: artifacts_and_creatures_they_control,
    }],
    ..oracle::ICEBREAKER_KRAKEN
};
