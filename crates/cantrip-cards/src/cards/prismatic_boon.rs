use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Choose a color. X target creatures gain protection from the chosen color until end of turn" (CR 608.2d, 702.16a):
/// each target still legal gains it (CR 608.2b).
fn creatures_gain_protection_from_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = cantrip_mechanics::choose_color(g, item.controller, item.object)?;
    // The protections are one instruction (CR 608.2c), so no state trigger judges between them.
    instruction(g, |g| {
        for creature in targets::legal_objects(g, item) {
            g.add_effect(item.object, creature, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.counted()], creatures_gain_protection_from_chosen_color),
    ..oracle::PRISMATIC_BOON
};
