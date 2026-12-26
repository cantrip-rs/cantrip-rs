use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 2/2 black Zombie creature token" (CR 111.4).
fn create_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(create_a_zombie, "Create a 2/2 black Zombie creature token."),
    mode(effects::destroy_first_target_no_regen, "Destroy target nonartifact, nonblack creature. It can't be regenerated.")
        .targets(&[targets::NONARTIFACT_NONBLACK_CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FEAST_OR_FAMINE };
