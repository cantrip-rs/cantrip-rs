use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent. For as long as that card remains exiled, its owner may cast it without paying its mana cost."
/// (CR 701.13a, 118.9, 400.7): the permission is the owner's and is for the object in exile, so it ends when the card leaves. Of
/// a merged permanent it is each card it became (CR 731.3c). A token exiled ceases to exist (CR 111.7) and can't be cast (the ruling). Its own timing, X of 0 and additional costs are the
/// rules' for any such cast.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    effects::exile_and_owners_may_play(g, &[permanent], PlayGrant { instead: Some(ManaCost::ZERO), ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONLAND_PERMANENT], effect), ..oracle::RELEASE_TO_THE_WIND };
