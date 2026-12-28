use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards and you gain 2 life." (CR 701.9b, 119.3): the opponent chooses the cards. An opponent
/// with fewer than two discards what they have, and the life is gained all the same (its ruling). With its one target illegal
/// the spell does not resolve, so no life is gained (CR 608.2b).
fn discard_two_and_gain_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<2>(g, item)?;
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], discard_two_and_gain_2_life),
    ..oracle::PURGE_THE_PROFANE
};
