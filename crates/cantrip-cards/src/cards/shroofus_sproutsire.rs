use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create that many 1/1 green Saproling creature tokens" (CR 111.1): as many as the damage that Saproling dealt that player
/// (`.damage_amount()`), all at once.
fn create_that_many_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, item.matched_damage_amount())?;
    Ok(())
}

/// Trample is a core keyword (CR 702.19). One trigger for each Saproling and player (CR 510.2, 603.2), not one for all of them.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Saproling) }>),
        create_that_many_saprolings,
        "Whenever a Saproling you control deals combat damage to a player, create that many 1/1 green Saproling creature tokens.",
    )
    .damage_amount()],
    ..oracle::SHROOFUS_SPROUTSIRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
