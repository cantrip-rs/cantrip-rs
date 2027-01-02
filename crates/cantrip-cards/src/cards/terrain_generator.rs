use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

/// "You may put a basic land card from your hand onto the battlefield tapped" (CR 608.2d): any basic land card of the hand
/// may be chosen, or none; asked whenever the hand has a card (CR 400.2). Putting a land onto the battlefield is not playing it,
/// so it uses no land play (CR 305.4).
fn may_put_a_basic_land_from_hand_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_onto_battlefield_tapped(g, item.controller, item.object, |g, c| g.chars(c).is(CardType::Land) && g.chars(c).supertypes.basic)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}").and(TAP),
            may_put_a_basic_land_from_hand_tapped,
            "{2}, {T}: You may put a basic land card from your hand onto the battlefield tapped.",
        ),
    ],
    ..oracle::TERRAIN_GENERATOR
};
