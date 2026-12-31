use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player loses 2 life and you gain 2 life. Create two Blood tokens." (CR 119.3, CR 111.10g) The Blood tokens are made
/// together, and only if the spell resolves: an illegal target means no life changes and no Blood (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_n_life_you_gain_n::<2>(g, item)?;
    g.end_sentence();
    tokens::create_by_rule(g, item.controller, &tokens::BLOOD, 2, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::VAMPIRES_KISS };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
