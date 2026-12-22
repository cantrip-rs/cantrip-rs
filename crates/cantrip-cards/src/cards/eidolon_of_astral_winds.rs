use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever this creature or another enchantment you control enters, choose target creature you control. Until
/// end of turn, that creature has base power and toughness 4/4 and gains flying." (CR 613.4b, 613.1f, 611.2a): the base 4/4 is
/// set in layer 7b, so it overwrites an earlier setting of the base P/T but not the modifications (the ruling), and the flying is
/// granted to the same creature for the same turn. "Has base power and toughness 4/4 and gains flying" is one instruction
/// (CR 608.2c): judged by the state triggers once both are done.
fn that_creature_has_base_4_4_and_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::set_first_target_base_pt::<4, 4>(g, item)?;
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        that_creature_has_base_4_4_and_flying,
        "Constellation — Whenever this creature or another enchantment you control enters, choose target creature you control. Until end of turn, that creature has base power and toughness 4/4 and gains flying.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::EIDOLON_OF_ASTRAL_WINDS
};
