use cantrip_api::*;
use cantrip_mechanics::{choose, damage_target, effects, select, targets, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

/// "Draw a card, then you may discard any number of land cards. When you discard one or more cards this way, ..." (CR 608.2d, 603.12):
/// the choice is over the whole hand, asked even with no land in it, so being asked tells nothing of what it holds (CR 400.2). The
/// second ability triggers once however many were discarded, with that number as its X.
fn draw_then_discard_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Discard, hand, select::land_cards(select::ANY_NUMBER))?;
    let discarded = g.discard_together(&chosen).len() as u32;
    if discarded > 0 {
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::None, discarded);
    }
    Ok(())
}

/// "Borborygmos and Fblthp deals twice that much damage to target creature" (CR 120.3): twice the number of cards discarded.
fn deal_twice_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 2 * item.x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            draw_then_discard_lands,
            "Whenever Borborygmos and Fblthp enters or attacks, draw a card, then you may discard any number of land cards. When you discard one or more cards this way, Borborygmos and Fblthp deals twice that much damage to target creature.",
        ),
        ability(cost("{1}{U}"), effects::put_this_into_library_below::<2>, "{1}{U}: Put Borborygmos and Fblthp into its owner's library third from the top."),
    ],
    delayed: &[delayed_trigger(
        deal_twice_that_much,
        "When you discard one or more cards this way, Borborygmos and Fblthp deals twice that much damage to target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::BORBORYGMOS_AND_FBLTHP
};
