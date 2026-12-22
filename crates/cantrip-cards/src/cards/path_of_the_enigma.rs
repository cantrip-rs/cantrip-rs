use cantrip_api::*;
use cantrip_mechanics::{effects, targets, vote};
use cantrip_oracle as oracle;

/// "Target player draws four cards. Will of the Planeswalkers."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, 4);
    vote::planeswalk_or_chaos(g, item, &CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), labels: &["planeswalk", "chaos"], ..oracle::PATH_OF_THE_ENIGMA };
