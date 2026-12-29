use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Untap all creatures you control. Creatures you control with flying get +2/+2 until end of turn." (CR 701.26b, 611.2c):
/// the untap first; then the creatures you control that have flying as that is carried out, and no other later (the ruling).
fn rally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_all_creatures_you_control(g, item)?;
    g.end_sentence();
    let you = item.controller;
    effects::pump_creatures_where(g, item.object, |g, id| g.controller(id) == you && g.chars(id).keywords.has(Keyword::Flying), 2, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], rally), ..oracle::RALLY_OF_WINGS };
