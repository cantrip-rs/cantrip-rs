use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose target opponent. You create X 3/3 green Beast creature tokens, where X is the number of artifacts that player
/// controls." (CR 608.2h, 111.1): the chosen player is the spell's target (CR 115.1), and their artifacts are counted as it
/// resolves.
fn beasts_for_their_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let artifacts = artifacts_you_control(g, player) as u32;
    tokens::create(g, item.controller, &tokens::BEAST_3_3, artifacts)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], beasts_for_their_artifacts), ..oracle::CURIOUS_HERD };

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
