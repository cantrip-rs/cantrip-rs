use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects, targets};
use cantrip_oracle as oracle;

/// "Target spell or permanent becomes the color of your choice until end of turn": its colors are the chosen one alone (CR 105.3,
/// 613.1e). A permanent spell stays that color as the permanent it becomes (CR 400.7a).
fn illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = targets::object(g, item, 0) else { return Ok(()) };
    let color = choose_color(g, item.controller, item.object)?;
    g.add_effect(item.object, object, EffectKind::SetColors(ColorSet::of(color)), Duration::EndOfTurn);
    Ok(())
}

pub static ILLUSION: CardDef = CardDef { spell: spell(&[targets::SPELL_OR_PERMANENT], illusion), ..oracle::ILLUSION };

/// Reality: "Destroy target artifact."
pub static REALITY: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    ..oracle::REALITY
};

pub static CARD: CardDef = CardDef { split: Some((&ILLUSION, &REALITY)), ..oracle::ILLUSION_REALITY };

pub static EXTRA: &[&CardDef] = &[&ILLUSION, &REALITY];
