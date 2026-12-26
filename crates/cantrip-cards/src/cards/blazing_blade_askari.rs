use cantrip_api::*;
use cantrip_mechanics::flanking;
use cantrip_oracle as oracle;

/// "This creature becomes colorless until end of turn" (CR 105.2, 613.1e): it has no colors until the cleanup step.
fn this_becomes_colorless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::SetColors(ColorSet::NONE), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        ability(cost("{2}"), this_becomes_colorless, "{2}: This creature becomes colorless until end of turn."),
    ],
    ..oracle::BLAZING_BLADE_ASKARI
};
