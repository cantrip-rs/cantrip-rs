use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "{4}{W}: Prevent all damage that would be dealt to this creature by target creature this turn." (CR 615.1): the effect is
/// about the targeted creature, the source of the damage, and names this creature as whom the damage is dealt to, so the core
/// prevents it only when that creature is the one dealt damage (`prevention::DAMAGE_DEALT_BY` checks the source alone).
fn prevent_damage_by_target_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(
        item.object,
        creature,
        EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::Object(item.object), shield: Shield::All },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{W}"), prevent_damage_by_target_to_this, "{4}{W}: Prevent all damage that would be dealt to this creature by target creature this turn.")
        .targets(&[targets::CREATURE])],
    granted_preventions: &[prevention::DAMAGE_DEALT_BY.text("Prevent all damage that would be dealt to this creature by target creature this turn.")],
    ..oracle::STONEWISE_FORTIFIER
};
