use cantrip_api::*;
use cantrip_mechanics::{choose, combat, effects, select};
use cantrip_oracle as oracle;

/// "Cast this spell only before combat or during combat before blockers are declared." (CR 506.8, 506.8c-d): before the first
/// combat phase's declare blockers step, or in any combat phase's beginning of combat or declare attackers step.
fn before_combat_or_before_blockers(q: &dyn Query, asker: &Asker) -> bool {
    combat::before_blockers_are_declared(q, asker) || combat::cast_only_before_blockers(q, asker)
}

/// "Roll two d20 and ignore the lower roll." (CR 706.6) "1—14 | Choose any number of creatures. They block this turn if able."
/// (CR 509.1c, 611.2c): chosen as it resolves, of anyone's, and the requirement lasts the turn. "15—20 | You choose which
/// creatures block this turn and how those creatures block." (CR 509.1, 101.1): you make every declaration of blockers until
/// the turn ends, under the same restrictions, requirements and costs. A result a modifier puts on neither row does nothing
/// (CR 706.3a).
fn frenzy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    match g.roll_and_keep_highest(you, 20, 2, 0).result {
        1..=14 => {
            let creatures = effects::creatures_on_the_battlefield(&*g);
            let rule = select::cards(select::ANY_NUMBER).called("creature");
            let chosen = choose::select(g, you, item.object, Purpose::Choose, creatures, rule)?;
            instruction(g, |g| {
                for &creature in &chosen {
                    g.add_effect(item.object, creature, EffectKind::MustBlock, Duration::EndOfTurn);
                }
            });
        }
        15..=20 => g.add_player_effect(you, item.object, EffectKind::ChoosesBlocks { opponents_only: false }, Duration::EndOfTurn),
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], frenzy), cast_only_if: Some(before_combat_or_before_blockers), ..oracle::BERSERKERS_FRENZY };
