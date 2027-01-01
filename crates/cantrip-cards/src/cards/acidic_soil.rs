use cantrip_api::*;
use cantrip_mechanics::lands_you_control;
use cantrip_oracle as oracle;

/// "Acidic Soil deals damage to each player equal to the number of lands they control." Each player's lands are counted as the
/// spell resolves, before any damage, and all of it is dealt together (CR 608.2h, 120.2, 101.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<_> = g.state().apnap().map(|p| (item.object, Target::Player(p), lands_you_control(g, p) as u32)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ACIDIC_SOIL };
