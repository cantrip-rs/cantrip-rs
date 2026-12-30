use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const RETURN: Question = Question::new("Return", "return target land card from your graveyard to the battlefield?", "", "Return", "Don't return");

/// "When this creature enters, you may return target land card from your graveyard to the battlefield." The choice is made as the
/// ability resolves (CR 603.5); a target that has left the graveyard by then is not asked about at all (CR 608.2b).
fn may_return_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_some() && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN))? {
        lands::return_target_land_card_from_graveyard(g, item, 0)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, may_return_land, "When this creature enters, you may return target land card from your graveyard to the battlefield.")
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::QUARRY_BEETLE
};
