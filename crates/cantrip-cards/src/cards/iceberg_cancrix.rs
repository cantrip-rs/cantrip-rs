use cantrip_api::*;
use cantrip_mechanics::{effects, snow, targets};
use cantrip_oracle as oracle;

const MILL: Question = Question::new("MillTwoCards", "have the target player mill two cards?", "Chosen as Iceberg Cancrix's ability resolves", "Mill two", "Don't");

/// "You may have target player mill two cards" (CR 608.2d, 701.17a): the target is chosen as the ability goes on the stack, whether
/// they mill as it resolves.
fn may_have_target_player_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MILL))? {
        effects::target_player_mills::<2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, snow::another_snow_permanent_you_control_enters),
        may_have_target_player_mill_two,
        "Whenever another snow permanent you control enters, you may have target player mill two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::ICEBERG_CANCRIX
};
