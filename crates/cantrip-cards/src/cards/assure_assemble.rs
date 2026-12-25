use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature. That creature gains indestructible until end of turn." (CR 122.1a, 702.12b): one
/// counter on the target, and indestructible until the end of the turn it is granted in. A target that has become illegal makes
/// the spell do nothing (CR 608.2b).
pub static ASSURE: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE],
        effects::plus_one_counters_on_first_target_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Indestructible]).0 }>,
    ),
    ..oracle::ASSURE
};

pub static ASSEMBLE: CardDef = CardDef { spell: spell(&[], tokens::create_elf_knights::<3>), ..oracle::ASSEMBLE };

pub static CARD: CardDef = CardDef { split: Some((&ASSURE, &ASSEMBLE)), ..oracle::ASSURE_ASSEMBLE };

pub static EXTRA: &[&CardDef] = &[&ASSURE, &ASSEMBLE, &tokens::ELF_KNIGHT];
