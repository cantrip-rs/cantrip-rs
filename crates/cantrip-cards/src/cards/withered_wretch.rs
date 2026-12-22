use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard." (CR 406.2): recorded as exiled with this creature, which no other ability of it asks about.
fn exile_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile_with(&[card], g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), exile_card, "{1}: Exile target card from a graveyard.")
        .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::WITHERED_WRETCH
};
