use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, kicker as kicked, targets};
use cantrip_oracle as oracle;

/// "Scorching Lava deals 2 damage to any target. If this spell was kicked, that creature can't be regenerated this turn and if it
/// would die this turn, exile it instead." (CR 702.33d, 701.19c, 614.1a): "that creature" is the target, if it is one.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if kicked::spell_was_kicked(&*g, item.object) {
        effects::damage_any_target_no_regen_and_exile_creature_if_it_dies(g, item, 2)
    } else {
        effects::damage_first_target::<2>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    spell: spell(&[targets::ANY], effect),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If this spell was kicked, that creature can't be regenerated this turn and if it would die this turn, exile it instead.")],
    ..oracle::SCORCHING_LAVA
};
