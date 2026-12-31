use cantrip_api::*;
use cantrip_mechanics::{kicker, targets};
use cantrip_oracle as oracle;

/// "Another target nonland permanent" (CR 115.1, 115.3): a nonland permanent not already chosen for this spell.
fn another_nonland_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONLAND_PERMANENT.filter)(q, asker, t) && !q.chosen_targets().contains(&t)
}

fn bounce(g: &mut dyn Game, item: &StackItem, slot: usize) {
    if let Some(permanent) = targets::object(g, item, slot) {
        g.return_to_hand(&[permanent]);
    }
}

/// "Return target nonland permanent to its owner's hand. If this spell was kicked, return another target nonland permanent to its
/// owner's hand." (CR 702.33g, 601.2c): the second target is there only if it was kicked. Each is returned in turn if it is still
/// a legal target, whatever became of the other (CR 608.2b, 608.2c).
fn return_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    bounce(g, item, 0);
    g.end_sentence();
    bounce(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::NONLAND_PERMANENT, target(another_nonland_permanent).between(0, 0).if_paid(1, 1)],
        return_them,
    ),
    optional_cost: Some(kicker::non_mana(sacrifice(1, targets::filters::land))),
    labels: &["Cast without kicking", "Kicker\u{2014}Sacrifice a land"],
    ..oracle::RUSHING_RIVER
};
