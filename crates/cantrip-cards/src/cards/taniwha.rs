use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, all lands you control phase out." (CR 503.1a, 702.26b): every land its controller controls,
/// together, and with them, indirectly, whatever is attached to them (CR 702.26g). They phase in during their controller's next
/// untap step (CR 502.1).
fn lands_you_control_phase_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.phase_out(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, lands_you_control_phase_out, "At the beginning of your upkeep, all lands you control phase out.")],
    ..oracle::TANIWHA
};
