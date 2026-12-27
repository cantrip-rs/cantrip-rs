use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +1/+0 until end of turn for each mana from a Treasure that was spent to cast this spell. Then
/// that creature deals damage equal to its power to target creature an opponent controls" (CR 106.3, 601.2h, 120.3). A copy of the
/// spell had no mana spent on it (CR 707.10), so it gives no power.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let spent = g.history().mana_from_spent_to_cast(item.object, SourceKind::Treasure);
    fight::pump_first_target_then_it_bites_second(g, item, spent as i32, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], effect),
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::SPOILS_OF_THE_HUNT
};
