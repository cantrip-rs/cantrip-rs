use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "If an opponent has eight or more cards in their graveyard" (CR 700.2, 601.2b): any one opponent, as the modes are chosen.
fn an_opponent_has_eight_cards_in_their_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| q.graveyard_of(p).len() >= 8)
}

/// Both modes run in printed order (CR 608.2c). "This spell can't be copied" is a keyword of its characteristics.
static MODAL: ModalDef = modes(&[
    mode(copy::copy_target_spell, "Copy target spell. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)")
        .targets(&[targets::SPELL]),
    mode(copy::create_token_copy_of_target, "Create a token that's a copy of target creature.").targets(&[targets::CREATURE]),
])
.up_to_if(an_opponent_has_eight_cards_in_their_graveyard, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SEE_DOUBLE };
