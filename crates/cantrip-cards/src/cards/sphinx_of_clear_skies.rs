use cantrip_api::*;
use cantrip_mechanics::{choose, domain, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top X cards of your library, where X is the number of basic land types among lands you control. An opponent separates
/// those cards into two piles. Put one pile into your hand and the other into your graveyard." (CR 701.20a, 700.3, 608.2c-d): X is
/// counted as the ability resolves (CR 608.2h); with no basic land type nothing is revealed and nobody is asked.
fn reveal_domain_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let types = domain::count(g, item.controller) as usize;
    choose::reveal_top_count_two_piles_one_to_hand_other_to_graveyard(g, item, types, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            reveal_domain_cards,
            "Domain \u{2014} Whenever this creature deals combat damage to a player, reveal the top X cards of your library, where X is the number of basic land types among lands you control. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard. (Piles can be empty.)",
        ),
    ],
    ..oracle::SPHINX_OF_CLEAR_SKIES
};
