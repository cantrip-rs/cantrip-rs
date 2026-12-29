use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets};
use cantrip_oracle as oracle;

/// "Breathe Flame - Klauth's Will deals X damage to each creature without flying." (CR 107.3a, 120.3): one damage event.
fn breathe_flame(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_without_flying_n(g, item, item.x)
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 601.2b, 700.2a): one
/// mode, or either or both while the condition holds as the modes are chosen. Both run in printed order (CR 608.2c).
/// "Smash Relics - Destroy up to X target artifacts and/or enchantments." (CR 701.8a): the targets still legal, together.
static MODAL: ModalDef = modes(&[
    mode(breathe_flame, "Breathe Flame \u{2014} Klauth's Will deals X damage to each creature without flying."),
    mode(effects::destroy_each_target, "Smash Relics \u{2014} Destroy up to X target artifacts and/or enchantments.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT.between(0, TargetSpec::COUNTED)]),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::KLAUTHS_WILL };
