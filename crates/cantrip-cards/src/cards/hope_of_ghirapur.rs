use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target player who was dealt combat damage by Hope of Ghirapur this turn" (CR 115.1): the sacrificed object itself, found in
/// what this turn's damage was dealt by (CR 608.2h), so a Hope that left and came back is another one (CR 400.7).
fn player_this_dealt_combat_damage(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(_)) && q.history().damage_dealt().any(|d| d.source == asker.source && d.combat && d.target == t)
}

fn target_player_cant_cast_noncreature_spells(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Player(player), Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        target_player_cant_cast_noncreature_spells,
        "Sacrifice Hope of Ghirapur: Until your next turn, target player who was dealt combat damage by Hope of Ghirapur this turn can't cast noncreature spells.",
    )
    .targets(&[target(player_this_dealt_combat_damage)])],
    lasting_rules: &[LastingRule {
        text: "Until your next turn, that player can't cast noncreature spells.",
        rule: LastingRuleKind::CantBeCast,
        applies: lasting_rules::noncreature_spells,
    }],
    ..oracle::HOPE_OF_GHIRAPUR
};
