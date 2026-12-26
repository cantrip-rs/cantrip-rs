use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player takes an extra turn after this one. Shuffle Beacon of Tomorrows into its owner's library" (CR 500.7, 608.2c, 701.24a): the
/// card goes from the stack to its owner's library, whoever cast it, and so never to a graveyard.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_takes_extra_turns::<1>(g, item)?;
    g.put_into_library(&[item.object], LibraryPlace::ShuffledIn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    ..oracle::BEACON_OF_TOMORROWS
};
