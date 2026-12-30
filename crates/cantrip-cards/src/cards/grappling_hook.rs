use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

const BLOCK_IT: Question = Question::new("Choose", "have target creature block the equipped creature this turn if able?", "", "Have it block", "Don't");

/// "You may have target creature block it this turn if able." (CR 509.1c, 608.2d): "it" is the creature that attacked, whatever this is
/// attached to by then, and the choice is made as the ability resolves (the rulings).
fn may_have_it_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(attacker), Some(blocker)) = (item.subject.object(), targets::object(g, item, 0)) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&BLOCK_IT))? {
        g.add_effect(item.object, blocker, EffectKind::MustBlockAttacker(attacker), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            may_have_it_blocked,
            "Whenever equipped creature attacks, you may have target creature block it this turn if able.",
        )
        .targets(&[targets::CREATURE]),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_double_strike, "Equipped creature has double strike.")],
    ..oracle::GRAPPLING_HOOK
};
