use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a basic land card. Put that card into your hand and all other
/// cards revealed this way into your graveyard." (CR 701.20a, 205.4a): a library with no basic land is revealed whole and
/// goes to the graveyard (the ruling).
fn reveal_until_a_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (land, rest) = library::reveal_until(g, item.controller, &|q, card| {
        let chars = q.chars(card);
        chars.is(CardType::Land) && chars.supertypes.basic
    });
    if let Some(land) = land {
        g.return_to_hand_revealed(&[land]);
    }
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}, {T}"),
        reveal_until_a_basic_land,
        "{G}, {T}: Reveal cards from the top of your library until you reveal a basic land card. Put that card into your hand and all other cards revealed this way into your graveyard.",
    )],
    ..oracle::HERMIT_DRUID
};
