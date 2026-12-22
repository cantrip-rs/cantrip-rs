use cantrip_api::*;
use cantrip_mechanics::{delayed, lands, statics};
use cantrip_oracle as oracle;

/// "If this permanent is on the battlefield, flip a coin. If you win the flip, exile this permanent and return it to the battlefield under
/// its owner's control at the beginning of the next end step. If you lose the flip, sacrifice it." (CR 705.2, 603.7c, 701.21a): the
/// permanent is the Sliver that has the ability; one that has left is a new object (CR 400.7) and no coin is flipped.
fn flip_for_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.is_on_battlefield(item.object) {
        return Ok(());
    }
    if g.flip_coin(item.controller) {
        let exiled = g.exile_all(&[item.object]);
        delayed::at_next_end_step_about(g, item, 1, &exiled);
    } else {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[
        ability(
            cost("{0}"),
            flip_for_this,
            "{0}: If this permanent is on the battlefield, flip a coin. If you win the flip, exile this permanent and return it to the battlefield under its owner's control at the beginning of the next end step. If you lose the flip, sacrifice it.",
        ),
        delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{0}: If this permanent is on the battlefield, flip a coin. If you win the flip, exile this permanent and return it to the battlefield under its owner's control at the beginning of the next end step. If you lose the flip, sacrifice it.\"",
    )],
    ..oracle::FRENETIC_SLIVER
};
