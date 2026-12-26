use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Another target permanent" (CR 115.1, 601.2c): any permanent on the battlefield but the one the first slot chose.
fn another_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id)) && !q.chosen_targets().contains(&t)
}

/// "+1: Tap target permanent, then untap another target permanent." (CR 701.26a-b): each if it is still a legal target, whether or
/// not the other is; either may be tapped or untapped already (the rulings).
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = targets::object(g, item, 0) {
        g.tap(permanent);
    }
    if let Some(permanent) = targets::object(g, item, 1) {
        g.untap(permanent);
    }
    Ok(())
}

/// "−7: Flip five coins. Take an extra turn after this one for each coin that comes up heads." (CR 705.3, 500.7): the flips are
/// neither won nor lost (the ruling).
fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let heads = g.flip_coins_for_heads(item.controller, 5).into_iter().filter(|&heads| heads).count();
    g.end_sentence();
    g.add_extra_turns(item.controller, heads as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Tap target permanent, then untap another target permanent.").targets(&[targets::PERMANENT, target(another_permanent)]),
        ability(loyalty(-2), effects::damage_first_target::<3>, "\u{2212}2: Ral Zarek deals 3 damage to any target.").targets(&[targets::ANY]),
        ability(loyalty(-7), minus_seven, "\u{2212}7: Flip five coins. Take an extra turn after this one for each coin that comes up heads."),
    ],
    ..oracle::RAL_ZAREK
};
