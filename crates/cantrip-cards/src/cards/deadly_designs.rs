use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When there are five or more plot counters on this enchantment" (CR 603.8): a state trigger, controlled by the enchantment's
/// controller whoever put the counters there. It triggers again only once the last one has left the stack.
fn five_or_more_plot_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Plot) >= 5
}

/// "Sacrifice it. If you do, destroy up to two target creatures" (CR 701.21a, 608.2c): the targets are destroyed only if the
/// ability's controller did sacrifice it, which they can't once another player controls it or it has left. With no targets chosen it
/// is still sacrificed.
fn sacrifice_this_then_destroy_the_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.sacrifice(item.controller, &[item.object]).is_empty() {
        return Ok(());
    }
    g.end_sentence();
    effects::destroy_each_target(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}"),
            effects::counters_on_self::<{ CounterKind::Plot as usize }, 1>,
            "{2}: Put a plot counter on this enchantment. Any player may activate this ability.",
        )
        .any_player_may_activate(),
        state_triggered(
            five_or_more_plot_counters,
            sacrifice_this_then_destroy_the_targets,
            "When there are five or more plot counters on this enchantment, sacrifice it. If you do, destroy up to two target creatures.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
    ],
    ..oracle::DEADLY_DESIGNS
};
