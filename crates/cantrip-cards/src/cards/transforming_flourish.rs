use cantrip_api::*;
use cantrip_mechanics::{choose, demonstrate, library, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact or creature you don't control. If that permanent is destroyed this way, its controller exiles cards
/// from the top of their library until they exile a nonland card, then they may cast that card without paying its mana cost" (CR
/// 701.8a, 701.13a, 608.2g, 118.9). The controller is read before the permanent leaves (CR 608.2h). One that was not destroyed -
/// indestructible, or regenerated - exiles nothing. The exiled cards stay in exile.
fn destroy_then_its_controller_exiles_and_casts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    if g.destroy_all(&[permanent]).is_empty() {
        return Ok(());
    }
    if let Some(card) = library::exile_until_any_nonland(g, controller, None) {
        choose::may_cast_free_card(g, controller, item.object, card, u32::MAX, Purpose::CastFree)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE_YOU_DONT_CONTROL], destroy_then_its_controller_exiles_and_casts),
    abilities: &[demonstrate::trigger("Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)")],
    ..oracle::TRANSFORMING_FLOURISH
};
