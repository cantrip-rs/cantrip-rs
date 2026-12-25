use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        tokens::create_elf_knights::<2>,
        "When this creature dies, create two 2/2 green and white Elf Knight creature tokens with vigilance.",
    )],
    ..oracle::CONCLAVE_CAVALIER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_KNIGHT];
