use cantrip_api::*;
use cantrip_mechanics::{protection, targets};
use cantrip_oracle as oracle;

fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    protection::gain_from_colorless_or_chosen_color_until_end_of_turn(g, item, creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effect, "{T}: Another target creature you control gains protection from colorless or from the color of your choice until end of turn.")
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::GIVER_OF_RUNES
};
