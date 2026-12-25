use cantrip_api::*;
use cantrip_mechanics::{hand, lands, offering, select};
use cantrip_oracle as oracle;

/// "Put up to two land cards from your hand onto the battlefield tapped" (CR 608.2d, 305.2): none, one or two, chosen together as the
/// ability resolves. They are not played, so they use no land play.
fn put_up_to_two_land_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_up_to_onto_battlefield_tapped(g, item.controller, item.object, select::land_cards(select::up_to(2)))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    optional_cost: Some(offering::optional(offering::of_subtype::<{ lands::sub(Subtype::Moonfolk) }>)),
    labels: &["Cast without offering", "Moonfolk offering: Sacrifice a Moonfolk"],
    abilities: &[ability(
        cost("{1}"),
        put_up_to_two_land_cards,
        "{1}: Put up to two land cards from your hand onto the battlefield tapped.",
    )],
    ..oracle::PATRON_OF_THE_MOON
};
