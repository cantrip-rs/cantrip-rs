use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life" (CR 508.5, 119.3): the defending
/// player is of the creature that attacked, not of this creature (`Query::defending_player` of the attacker), one trigger for each
/// attacking creature (`triggers::creature_you_control_attacks`). The gain does not depend on the loss.
fn defending_player_of_attacker_loses_1_you_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    if let Some(defending) = g.defending_player(attacker) {
        g.lose_life(defending, 1);
    }
    g.gain_life(item.controller, 1);
    Ok(())
}

/// "Creatures your opponents control block this turn if able, and you choose how those creatures block" (CR 509.1, 509.1c): the
/// requirement is a rule of the game about an open set, so a creature that arrives later this turn is under it too (CR 611.2c),
/// and you make the declaration of blockers in the place of each defending player who is your opponent until the turn ends
/// (`EffectKind::ChoosesBlocks`).
fn opponents_creatures_block_this_turn_and_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
        g.add_player_effect(item.controller, item.object, EffectKind::ChoosesBlocks { opponents_only: true }, Duration::EndOfTurn);
    });
    Ok(())
}

/// The creatures the rule is about: each one an opponent of the ability's controller controls as blockers are declared.
fn creature_an_opponent_controls(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.state().opponents(asker.controller).any(|p| p == q.controller(id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::creature_you_control_attacks),
            defending_player_of_attacker_loses_1_you_gain_1,
            "Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life.",
        ),
        ability(
            cost("{3}{R/W}{R/W}"),
            opponents_creatures_block_this_turn_and_you_choose,
            "{3}{R/W}{R/W}: Creatures your opponents control block this turn if able, and you choose how those creatures block.",
        ),
    ],
    lasting_rules: &[LastingRule {
        text: "Creatures your opponents control block this turn if able.",
        rule: LastingRuleKind::MustBlock,
        applies: creature_an_opponent_controls,
    }],
    ..oracle::BRUTAL_HORDECHIEF
};
