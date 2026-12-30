use cantrip_api::*;
use cantrip_mechanics::{kicker, prevention, targets};
use cantrip_oracle as oracle;

/// The target in `slot`, if it is still a legal one, deals no combat damage this turn: the prevention effect listed `index`th below.
fn stop_target(g: &mut dyn Game, item: &StackItem, slot: usize, index: u8) {
    let Some(creature) = targets::object(g, item, slot) else { return };
    let prevention = EffectKind::Prevention { card: item.ability.card, index, to: Target::None, shield: Shield::All };
    g.add_effect(item.object, creature, prevention, Duration::EndOfTurn);
}

/// "Prevent all combat damage target creature would deal this turn. If this spell was kicked, prevent all combat damage another
/// target creature would deal this turn." (CR 615.1): the second target is there only if the spell was kicked (CR 702.33g, 601.2c).
/// Each creature is stopped if it is still a legal target, whatever became of the other (CR 608.2b).
fn stop_their_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    stop_target(g, item, 0, 0);
    g.end_sentence();
    stop_target(g, item, 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(0, 0).if_paid(1, 1)],
        stop_their_combat_damage,
    ),
    optional_cost: Some(kicker::non_mana(sacrifice(1, targets::filters::land))),
    labels: &["Cast without kicking", "Kicker\u{2014}Sacrifice a land"],
    granted_preventions: &[
        prevention::COMBAT_DAMAGE_DEALT_BY.text("Prevent all combat damage target creature would deal this turn."),
        prevention::COMBAT_DAMAGE_DEALT_BY.text("If this spell was kicked, prevent all combat damage another target creature would deal this turn."),
    ],
    ..oracle::FALLING_TIMBER
};
