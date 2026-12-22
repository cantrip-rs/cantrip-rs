use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ZealotDealsDamage",
    "have Zealot il-Vec deal 1 damage to the target creature?",
    "If you do, Zealot il-Vec's combat damage is prevented this turn",
    "Deal 1 damage",
    "Don't",
);

/// "Whenever this creature attacks and isn't blocked, you may have it deal 1 damage to target creature. If you do, prevent all
/// combat damage this creature would deal this turn" (CR 603.2, 608.2c, 615.1): asked as the ability resolves.
/// The damage and the prevention are both about this creature; the prevention happens only if the damage was chosen.
fn deal_one_then_prevent_its_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    damage_target(g, item, 0, 1);
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
        deal_one_then_prevent_its_combat_damage,
        "Whenever this creature attacks and isn't blocked, you may have it deal 1 damage to target creature. If you do, prevent all combat damage this creature would deal this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY
        .text("Prevent all combat damage that this creature would deal this turn.")],
    ..oracle::ZEALOT_IL_VEC
};
