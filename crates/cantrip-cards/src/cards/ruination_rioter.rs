use cantrip_api::*;
use cantrip_mechanics::{effects, land_cards_in_graveyard, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "You may have it deal damage to any target equal to the number of land cards in your graveyard": the cards are counted as the
/// ability resolves (CR 608.2h).
fn may_deal_damage_for_each_land_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = count_u32(land_cards_in_graveyard(g, item.controller));
    effects::may_have_this_deal_damage_to_target(g, item, lands)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        may_deal_damage_for_each_land_card,
        "When this creature dies, you may have it deal damage to any target equal to the number of land cards in your graveyard.",
    )
    .targets(&[targets::ANY])],
    ..oracle::RUINATION_RIOTER
};
