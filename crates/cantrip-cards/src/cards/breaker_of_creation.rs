use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{annihilator, CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "When you cast this spell, you gain 1 life for each colorless permanent you control." (CR 119.3, 105.2c): the permanents
/// are counted as the trigger resolves, lands and artifacts included, a permanent of two or more colors not counted.
fn gain_life_for_each_colorless_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let colorless = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).colors.is_empty()).count();
    effects::gain_life(g, item, colorless as i32)
}

pub static CARD: CardDef = CardDef {
    // "Hexproof from each color" (CR 702.11d): not plain hexproof, so no keyword in the content JSON.
    hexproof_from: HexproofFrom::EACH_COLOR,
    abilities: &[
        triggered(
            CAST_THIS_SPELL,
            gain_life_for_each_colorless_permanent,
            "When you cast this spell, you gain 1 life for each colorless permanent you control.",
        ),
        annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)"),
    ],
    ..oracle::BREAKER_OF_CREATION
};
