use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets};
use cantrip_oracle as oracle;

/// "Creatures that player controls" (CR 611.2c): asked as the rule is read, so it takes in a creature that arrives under that
/// player's control later.
fn creatures_that_player_controls(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && about.player() == Some(q.controller(id))
}

/// "+2: During target opponent's next turn, creatures that player controls attack Gideon Jura if able." (CR 508.1d, 611.2a): a
/// requirement in each declare attackers step of that turn, to attack him and not his controller. It asks nothing once he has left.
fn attack_him_during_their_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.add_lasting_rule(item, 0, Target::Player(player), Duration::DuringNextTurnOf(player));
    }
    Ok(())
}

fn becomes_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::planeswalker_becomes_creature_preventing_damage(g, item, (6, 6), None, &[Subtype::Human, Subtype::Soldier], Keywords::NONE, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(2),
            attack_him_during_their_next_turn,
            "+2: During target opponent's next turn, creatures that player controls attack Gideon Jura if able.",
        )
        .targets(&[targets::OPPONENT]),
        ability(loyalty(-2), effects::destroy_first_target, "\u{2212}2: Destroy target tapped creature.").targets(&[targets::TAPPED_CREATURE]),
        ability(
            loyalty(0),
            becomes_a_creature,
            "0: Until end of turn, Gideon Jura becomes a 6/6 Human Soldier creature that's still a planeswalker. Prevent all damage that would be dealt to him this turn.",
        ),
    ],
    lasting_rules: &[LastingRule {
        text: "During target opponent's next turn, creatures that player controls attack Gideon Jura if able.",
        rule: LastingRuleKind::MustAttackThis,
        applies: creatures_that_player_controls,
    }],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to him this turn.")],
    ..oracle::GIDEON_JURA
};
