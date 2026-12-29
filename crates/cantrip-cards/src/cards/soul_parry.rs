use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent all damage one or two target creatures would deal this turn" (CR 615.1, 611.2a): an effect about each target still legal (CR 608.2b).
fn stop_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for slot in 0..item.target_count as usize {
            if let Some(creature) = targets::object(g, item, slot) {
                let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All };
                g.add_effect(item.object, creature, kind, Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(1, 2)], stop_each_target),
    granted_preventions: &[prevention::DAMAGE_DEALT_BY.text("Prevent all damage one or two target creatures would deal this turn.")],
    ..oracle::SOUL_PARRY
};
