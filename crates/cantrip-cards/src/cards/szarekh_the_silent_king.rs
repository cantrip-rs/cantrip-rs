use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

fn mill_and_take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vehicle = g.words(item.object).subtype(Subtype::Vehicle);
    library::mill_then_may_take_into_hand(g, item.controller, item.object, 3, "artifact creature or Vehicle", |c| {
        (c.is(CardType::Artifact) && c.is(CardType::Creature)) || c.has_subtype(vehicle)
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        mill_and_take,
        "My Will Be Done \u{2014} Whenever Szarekh attacks, mill three cards. You may put an artifact creature card or Vehicle card from among the cards milled this way into your hand.",
    )],
    ..oracle::SZAREKH_THE_SILENT_KING
};
