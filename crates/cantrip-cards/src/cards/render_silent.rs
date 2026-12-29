use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. Its controller can't cast spells this turn." (CR 701.6a, 101.2, 611.2a): its controller is the one it had on the
/// stack (CR 608.2h), and can't cast also when the spell can't be countered (the ruling); with its one target gone the spell doesn't
/// resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    g.add_player_effect(item.controller, item.object, EffectKind::CantCastSpellsFrom(its_controller, CastZones::ALL), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::RENDER_SILENT };
