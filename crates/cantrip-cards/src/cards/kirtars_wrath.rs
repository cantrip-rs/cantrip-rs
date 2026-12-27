use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Destroy all creatures. They can't be regenerated. Threshold — If there are seven or more cards in your graveyard, instead destroy
/// all creatures, then create two 1/1 white Spirit creature tokens with flying." (CR 701.8, 608.2c): the threshold is read before
/// the destruction, since the creatures destroyed go to graveyards and would otherwise count toward it. The tokens are created
/// after the destruction, so they survive it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let instead = cantrip_mechanics::threshold(g, item.controller);
    effects::destroy_all_creatures_no_regen(g, item)?;
    if instead {
        tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::KIRTARS_WRATH };
