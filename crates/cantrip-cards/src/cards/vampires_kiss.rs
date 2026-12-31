use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target player loses 2 life and you gain 2 life. Create two Blood tokens." (CR 119.3, 111.10g, 608.2b): the tokens are made
/// together; with the player no longer a legal target nothing happens at all (the ruling).
fn vampires_kiss(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_n_life_you_gain_n::<2>(g, item)?;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::BLOOD, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], vampires_kiss), ..oracle::VAMPIRES_KISS };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
