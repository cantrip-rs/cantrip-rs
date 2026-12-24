use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Creatures that player controls" (CR 611.2c): asked as the rule is read, so it takes in a creature that arrives under that
/// player's control later.
fn creatures_that_player_controls(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && about.player() == Some(q.controller(id))
}

/// "During target player's next turn, creatures that player controls attack you if able." (CR 508.1d, 611.2a): a requirement
/// that waits for that player's next turn and lasts as long as that turn does. "You" is the player who cast Taunt.
fn attack_you_during_their_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.add_lasting_rule(item, 0, Target::Player(player), Duration::DuringNextTurnOf(player));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], attack_you_during_their_next_turn),
    lasting_rules: &[LastingRule {
        text: "During target player's next turn, creatures that player controls attack you if able.",
        rule: LastingRuleKind::MustAttackYou,
        applies: creatures_that_player_controls,
    }],
    ..oracle::TAUNT
};
