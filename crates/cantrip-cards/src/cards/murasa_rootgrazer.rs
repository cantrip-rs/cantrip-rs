use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets};
use cantrip_oracle as oracle;

/// "{T}: You may put a basic land card from your hand onto the battlefield." (CR 608.2d): the card is chosen as the ability
/// resolves from basic lands in the controller's hand; nothing enters when none is chosen.
fn may_put_basic_land_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, c| g.chars(c).is(CardType::Land) && g.chars(c).supertypes.basic)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, may_put_basic_land_from_hand, "{T}: You may put a basic land card from your hand onto the battlefield."),
        ability(TAP, effects::return_first_target_to_hand, "{T}: Return target basic land you control to its owner's hand.")
            .targets(&[targets::BASIC_LAND_YOU_CONTROL]),
    ],
    ..oracle::MURASA_ROOTGRAZER
};
