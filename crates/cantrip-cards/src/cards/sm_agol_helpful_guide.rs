use cantrip_api::*;
use cantrip_mechanics::{history, library, targets, the_ring, triggers};
use cantrip_oracle as oracle;

/// "target opponent reveals cards from the top of their library until they reveal a land card. Put that card onto the battlefield
/// tapped under your control and the rest into their graveyard" (CR 701.20, 400.3). The land enters under the Sméagol controller
/// (CR 110.2a) while the revealed cards belong to the opponent, so the rest go to that opponent's graveyard (CR 404.3).
fn reveal_a_land_for_you_and_rest_to_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else {
        return Ok(());
    };
    let (land, rest) = library::reveal_until(g, opponent, &|q, card| q.chars(card).is(CardType::Land));
    if let Some(land) = land {
        g.put_onto_battlefield(land, item.controller, true)?;
    }
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            the_ring::the_ring_tempts_you,
            "At the beginning of your end step, if a creature died under your control this turn, the Ring tempts you.",
        )
        .condition(history::a_creature_died_under_your_control_this_turn),
        triggered(
            the_ring::RING_TEMPTS_YOU,
            reveal_a_land_for_you_and_rest_to_their_graveyard,
            "Whenever the Ring tempts you, target opponent reveals cards from the top of their library until they reveal a land card. Put that card onto the battlefield tapped under your control and the rest into their graveyard.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::SM_AGOL_HELPFUL_GUIDE
};
