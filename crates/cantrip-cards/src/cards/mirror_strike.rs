use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

/// The effect names no new recipient (`into`): "its controller" is read as the damage would be dealt.
fn strike_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    redirection::this_turn(g, item, 0, creature, Target::Player(item.controller), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::UNBLOCKED_CREATURE], strike_back),
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, redirection::combat_damage_by_the_creature, replacements::dealt_to_its_sources_controller_instead,
        "the damage is dealt to the creature's controller instead")
        .text("All combat damage that would be dealt to you this turn by target unblocked creature is dealt to its controller instead.")],
    ..oracle::MIRROR_STRIKE
};
