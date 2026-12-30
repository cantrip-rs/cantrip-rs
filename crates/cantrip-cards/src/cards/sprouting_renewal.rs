use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 2/2 green and white Elf Knight creature token with vigilance." (CR 111.1)
fn elf_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELF_KNIGHT, 1)?;
    Ok(())
}

/// "Choose one —" (CR 700.2): one mode, its own target if it has one (CR 700.2c).
static MODAL: ModalDef = modes(&[
    mode(elf_knight, "Create a 2/2 green and white Elf Knight creature token with vigilance."),
    mode(effects::destroy_first_target, "Destroy target artifact or enchantment.").targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SPROUTING_RENEWAL };

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_KNIGHT];
