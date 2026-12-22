use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{hand, tokens};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a nonland card from it. That player discards that card." then "Amass Orcs 2."
/// (CR 701.9, 701.47a): the discard first, then the amass; with the opponent gone the spell has no legal target and does nothing.
fn discard_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::target_opponent_discards_chosen_nonland(g, item)?;
    amass_orcs::<2>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], discard_then_amass),
    ..oracle::THE_TORMENT_OF_GOLLUM
};
