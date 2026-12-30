use cantrip_api::*;
use cantrip_mechanics::{lands, permanents_with_subtype_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-X until end of turn, where X is the number of Elves you control." X is counted as the ability
/// resolves (CR 608.2h), Lys Alana herself among them (the ruling); the effect is fixed from then on (CR 611.2a).
fn shrink_by_your_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let x = permanents_with_subtype_you_control(g, item.controller, elf) as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{T}").and(discard(1, targets::filters::land_type::<{ lands::sub(Subtype::Elf) }>)), shrink_by_your_elves, "{T}, Discard an Elf card: Target creature gets -X/-X until end of turn, where X is the number of Elves you control.")
        .targets(&[targets::CREATURE])],
    ..oracle::LYS_ALANA_SCARBLADE
};
