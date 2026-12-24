use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create three 1/1 green Elf Warrior creature tokens, then mill three cards." (CR 603.6c, 111.1,
/// 701.17): the three tokens are made first, then the controller of the dead creature mills three of their own library cards.
fn create_three_elf_warriors_then_mill_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELF_WARRIOR, 3)?;
    effects::you_mill::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_three_elf_warriors_then_mill_three,
        "When this creature dies, create three 1/1 green Elf Warrior creature tokens, then mill three cards.",
    )],
    ..oracle::EYEBLIGHT_CULLERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
