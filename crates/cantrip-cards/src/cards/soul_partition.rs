use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Exile target nonland permanent. For as long as that card remains exiled, its owner may play it. A spell cast by an opponent
/// this way costs {2} more to cast." (CR 406.2, 400.7, 601.2f, 102.2): the permission is the owner's; the {2} more is only for an
/// owner who is an opponent of this spell's controller. A token is no card and gets none (CR 111.7).
fn exile_and_owner_may_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    let more = if g.state().opponents(item.controller).any(|opponent| opponent == owner) { 2 } else { 0 };
    effects::exile_and_owners_may_play(g, &[permanent], PlayGrant { lands: true, more, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONLAND_PERMANENT], exile_and_owner_may_play), ..oracle::SOUL_PARTITION };
