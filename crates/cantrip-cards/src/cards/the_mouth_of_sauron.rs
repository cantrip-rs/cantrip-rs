use cantrip_api::*;
use cantrip_mechanics::amass::amass;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "When The Mouth of Sauron enters, target player mills three cards. Then amass Orcs X, where X is the number of instant and sorcery
/// cards in that player's graveyard." (CR 701.17a, 701.47a): X is read after the mill, from the targeted player's graveyard.
fn mill_then_amass_by_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_mills::<3>(g, item)?;
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = effects::instant_and_sorcery_cards_in_graveyard(g, player);
    amass(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, x)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, mill_then_amass_by_their_graveyard, "When The Mouth of Sauron enters, target player mills three cards. Then amass Orcs X, where X is the number of instant and sorcery cards in that player's graveyard.")
        .targets(&[targets::PLAYER])],
    ..oracle::THE_MOUTH_OF_SAURON
};
