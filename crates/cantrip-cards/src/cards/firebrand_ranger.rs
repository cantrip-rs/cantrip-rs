use cantrip_api::*;
use cantrip_mechanics::{hand, lands};
use cantrip_oracle as oracle;

/// "{G}, {T}: You may put a basic land card from your hand onto the battlefield." The land is put, not played, so the land
/// drop is not used (CR 305.4); it enters untapped, as the ability does not say otherwise.
fn put_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, c| lands::is_basic_land_card(g, c))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}, {T}"),
        put_basic_land,
        "{G}, {T}: You may put a basic land card from your hand onto the battlefield.",
    )],
    ..oracle::FIREBRAND_RANGER
};
