use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Concussive Bolt deals 4 damage to target player or planeswalker. Metalcraft — If you control three or more artifacts, creatures
/// controlled by that player or by that planeswalker's controller can't block this turn" (CR 120.3, 509.1b). That is
/// a rule about the player until the turn ends, so it reaches creatures that arrive under their control later (CR 611.2c). A
/// planeswalker's controller is read before the damage; nothing happens if the target is no longer legal (CR 608.2b). The caster's
/// artifacts are counted once the damage is dealt, in the order written (CR 608.2c).
fn concussive_bolt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.target_legal(item, 0) {
        return Ok(());
    }
    let defender = match g.state().target(item, 0) {
        Target::Player(player) => player,
        Target::Object(planeswalker) => g.controller(planeswalker),
        _ => return Ok(()),
    };
    effects::damage_first_target::<4>(g, item)?;
    if artifacts_you_control(g, item.controller) >= 3 {
        g.add_lasting_rule(item, 0, Target::Player(defender), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], concussive_bolt),
    lasting_rules: &[LastingRule {
        text: "Creatures controlled by that player or by that planeswalker's controller can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: lasting_rules::creatures_that_player_controls,
    }],
    ..oracle::CONCUSSIVE_BOLT
};
