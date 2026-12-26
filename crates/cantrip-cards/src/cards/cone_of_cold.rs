use cantrip_api::*;
use cantrip_mechanics::{
    effects,
    replacements::{enter_tapped, opponents_enter_tapped_applies, opponents_enter_tapped_apply},
};
use cantrip_oracle as oracle;

/// Every creature the opponents of the spell's controller control as it resolves.
fn opponents_creatures(g: &mut dyn Game, item: &StackItem) -> Vec<ObjectId> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    g.state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && opponents.contains(&g.controller(id)))
        .collect()
}

/// "Roll a d20. 1—9 | Tap all creatures your opponents control. 10—19 | Tap all ... Those creatures don't untap during their
/// controllers' next untap steps. 20 | ... Until your next turn, creatures your opponents control enter tapped."
fn cone_of_cold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = opponents_creatures(g, item);
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::tap_each_creature_opponents_control(g, item)?,
        10..=19 => effects::tap_these_and_keep_them_tapped(g, item, &creatures),
        20 => {
            effects::tap_these_and_keep_them_tapped(g, item, &creatures);
            g.end_sentence();
            let rule = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None };
            g.add_player_effect(item.controller, item.object, rule, Duration::UntilNextTurnOf(item.controller));
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], cone_of_cold),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        |q, me, _, proposal| opponents_enter_tapped_applies::<{ enter_tapped::CREATURES }>(q, me, proposal),
        |q, me, _, proposal| opponents_enter_tapped_apply(q, me, proposal),
        "creatures your opponents control enter tapped until your next turn",
    )
    .text("Creatures your opponents control enter tapped.")],
    ..oracle::CONE_OF_COLD
};
