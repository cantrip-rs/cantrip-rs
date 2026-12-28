use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player draws X cards. Shuffle Blue Sun's Zenith into its owner's library." (CR 121.1, 608.2c, 701.24a): the card
/// goes from the stack to its owner's library after the draw, only if the spell resolves (the 2011-06-01 ruling); a copy just
/// ceases to exist.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, item.x);
    g.end_sentence();
    g.put_into_library(&[item.object], LibraryPlace::ShuffledIn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::BLUE_SUNS_ZENITH };
