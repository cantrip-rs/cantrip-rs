use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Target creature you control has base power 2 until end of turn" (CR 613.4b, 611.2a): the first target, if still legal,
/// gets a layer 7b setting effect for power only; its toughness is untouched.
fn target_creature_has_base_power_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, target, EffectKind::SetPower(2), Duration::EndOfTurn);
    Ok(())
}

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, target creature you control has base power 2 until end of turn." (CR 207.2c, 603.2, 115.1, 613.4b)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, target_creature_has_base_power_two, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, target creature you control has base power 2 until end of turn.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::SYMMETRY_SAGE
};
