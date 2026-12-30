use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature you control has base power and toughness 5/5 and gains trample." (CR 613.4b, 611.2a, 702.19b):
/// one instruction, so the base setting (layer 7b) and the granted trample are made together. Trample is printed on Creeperhulk too.
fn target_creature_base_five_five_and_gains_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::set_first_target_base_pt::<5, 5>(g, item)?;
        effects::targets_gain(g, item, Keyword::Trample)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{G}"),
            target_creature_base_five_five_and_gains_trample,
            "{1}{G}: Until end of turn, target creature you control has base power and toughness 5/5 and gains trample.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::CREEPERHULK
};
