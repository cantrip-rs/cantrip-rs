use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, target
/// creature gets -3/-3 until end of turn" (CR 603.6a, 608.2c): the shared processor (`processors::may_process_a_card`), then the
/// targeted pump. The target is chosen as the trigger goes on the stack (CR 603.3d).
fn process_then_target_creature_gets_minus_3_minus_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if processors::may_process_a_card(g, item)? {
        effects::target_creature_gets::<-3, -3>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        process_then_target_creature_gets_minus_3_minus_3,
        "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, target creature gets -3/-3 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::WASTELAND_STRANGLER
};
