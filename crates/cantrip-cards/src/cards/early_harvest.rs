use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player untaps all basic lands they control." (CR 701.26b, 205.4): the lands that player controls as it resolves that
/// have the basic supertype, untapped together.
fn untap_their_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let lands: Vec<ObjectId> = (g.permanents_of(player).into_iter())
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Land) && chars.supertypes.basic
        })
        .collect();
    g.untap_together(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], untap_their_basic_lands), ..oracle::EARLY_HARVEST };
