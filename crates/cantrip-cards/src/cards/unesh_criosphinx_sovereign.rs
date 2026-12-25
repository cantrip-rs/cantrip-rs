use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction, lands, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top four cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the
/// other into your graveyard." (CR 701.20a, 700.3, 608.2c-d): you choose the pile, and the opponent, who is not targeted (the rulings).
fn reveal_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::reveal_top_cards_two_piles_one_to_hand_other_to_graveyard::<4, false>(g, item)?;
    Ok(())
}

/// "Sphinx spells you cast cost {2} less to cast" works only from the battlefield, so never for Unesh itself (CR 113.6, the ruling).
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<2, { lands::sub(Subtype::Sphinx) }>],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Sphinx) }>),
        reveal_four,
        "Whenever Unesh or another Sphinx you control enters, reveal the top four cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard.",
    )],
    ..oracle::UNESH_CRIOSPHINX_SOVEREIGN
};
