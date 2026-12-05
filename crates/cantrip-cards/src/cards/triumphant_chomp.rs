use cantrip_api::*;
use cantrip_mechanics::{damage_target, greatest_power, targets};
use cantrip_oracle as oracle;

/// "Triumphant Chomp deals damage to target creature equal to 2 or the greatest power among Dinosaurs you control, whichever is
/// greater" (CR 208.1): the greatest power among the Dinosaurs the caster controls as this resolves (CR 608.2h), through the
/// Dinosaur word of this spell's own text (CR 612.2) - only a creature has a power (CR 208.3); with none, or only a power below 2
/// (a negative one counts as 0, CR 107.1b), it deals 2.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dinosaur = g.words(item.object).subtype(Subtype::Dinosaur);
    let greatest = u32::try_from(greatest_power::among_creatures_you_control_where(g, item.controller, |c| c.has_subtype(dinosaur))).unwrap_or(0).max(2);
    damage_target(g, item, 0, greatest);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::TRIUMPHANT_CHOMP };
