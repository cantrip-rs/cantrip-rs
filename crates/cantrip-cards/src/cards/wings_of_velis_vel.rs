use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Flying, the keyword the target gains.
const FLYING: u128 = Keywords::of(&[Keyword::Flying]).0;

/// "Until end of turn, target creature has base power and toughness 4/4, gains all creature types, and gains flying" (CR 611.2a,
/// 613.1d, 613.1f, 613.4b): one sentence joined by "and", so one instruction (CR 608.2c). The 4/4 is a layer 7b setting, the creature
/// types are layer 4, and the flying is layer 6. With no legal target nothing happens (CR 608.2b).
fn base_4_4_every_type_and_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::set_first_target_base_pt::<4, 4>(g, item)?;
        if let Some(creature) = targets::object(g, item, 0) {
            g.add_effect(item.object, creature, EffectKind::AddAllCreatureTypes, Duration::EndOfTurn);
        }
        effects::first_target_gains_until_end_of_turn::<FLYING>(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], base_4_4_every_type_and_flying),
    ..oracle::WINGS_OF_VELIS_VEL
};
