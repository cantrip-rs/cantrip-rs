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

/// The 2/2 green and white Elf Knight creature token with vigilance Assemble makes (CR 111.1, 702.20a).
static ELF_KNIGHT: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    ..token!(Elf Knight)
};

/// "Create three 2/2 green and white Elf Knight creature tokens with vigilance." (CR 111.1): three Elf Knights under the controller
/// of the resolving spell.
fn create_three_elf_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELF_KNIGHT, 3)?;
    Ok(())
}

pub static ASSEMBLE: CardDef = CardDef { spell: spell(&[], create_three_elf_knights), ..oracle::ASSEMBLE };

pub static CARD: CardDef = CardDef { split: Some((&ASSURE, &ASSEMBLE)), ..oracle::ASSURE_ASSEMBLE };

pub static EXTRA: &[&CardDef] = &[&ASSURE, &ASSEMBLE, &ELF_KNIGHT];
