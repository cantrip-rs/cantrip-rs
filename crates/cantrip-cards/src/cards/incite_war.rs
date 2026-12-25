use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, targets};
use cantrip_oracle as oracle;

/// "Creatures target player controls attack this turn if able" (CR 508.1d, 611.2a): a creature the lasting rule's `about`
/// player controls must attack when that player's combat comes, as Blinding Beam's rule about its player does. The creature
/// is the player's as it is checked, so a creature that player gets later is bound too.
fn creatures_target_player_controls(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && matches!(about, Target::Player(player) if player == q.controller(id))
}

/// Mode 1's target is the player; the rule is about that player (CR 611.2c, 115.1).
fn target_player_creatures_must_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2). Entwined, the attack requirement comes first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(target_player_creatures_must_attack, "Creatures target player controls attack this turn if able.").targets(&[targets::PLAYER]),
    mode(
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike]).0 }>,
        "Creatures you control gain first strike until end of turn.",
    ),
]);

/// "Entwine {2}" (CR 702.42a), on top of {2}{R}.
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    lasting_rules: &[LastingRule {
        text: "Creatures target player controls attack this turn if able.",
        rule: LastingRuleKind::MustAttack,
        applies: creatures_target_player_controls,
    }],
    ..oracle::INCITE_WAR
};
