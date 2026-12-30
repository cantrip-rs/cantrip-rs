use cantrip_api::*;
use cantrip_mechanics::domain;
use cantrip_oracle as oracle;

/// "Domain \u{2014} You gain 2 life for each basic land type among lands you control." (CR 207.2c, 305.6): the count is made as
/// the spell resolves (CR 608.2h).
fn gain_life_by_domain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let types = domain::count(g, item.controller) as i32;
    g.gain_life(item.controller, 2 * types);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], gain_life_by_domain), ..oracle::WANDERING_STREAM };
