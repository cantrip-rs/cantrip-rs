use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target player can't cast spells this turn. If this spell was kicked, creatures can't attack this turn." (CR 601.3, 508.1c,
/// 702.33d, 611.2c): the first is about that player, from every zone, for the rest of the turn; the second is about every
/// creature, those that arrive later included, and changes nothing about an attack already made.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.add_player_effect(item.controller, item.object, EffectKind::CantCastSpellsFrom(player, CastZones::ALL), Duration::EndOfTurn);
    if item.kicked > 0 {
        g.end_sentence();
        g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], resolve),
    kicker: kicker(mana("{W}")),
    lasting_rules: &[LastingRule {
        text: "Creatures can't attack this turn.",
        rule: LastingRuleKind::CantAttack,
        applies: lasting_rules::every_creature,
    }],
    ..oracle::ORIMS_CHANT
};
