use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target artifact or creature card from a graveyard" (CR 115.1): any player's.
fn artifact_or_creature_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Artifact, CardType::Creature])
}

/// "Put target artifact or creature card from a graveyard onto the battlefield under your control. Shuffle Beacon of Unrest into
/// its owner's library." (CR 110.2a, 701.24a): with its only target illegal the spell doesn't resolve and isn't shuffled (the
/// card's ruling); a card that can't enter stays where it is and the Beacon is shuffled all the same (CR 101.3).
fn beacon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_battlefield(g, item)?;
    g.end_sentence();
    effects::shuffle_this_into_its_owners_library(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(artifact_or_creature_card_in_a_graveyard)], beacon), ..oracle::BEACON_OF_UNREST };
