use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::triggers::creature_attacks_with_another;
use cantrip_mechanics::{choose, delayed, hand, library, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking.
/// Put the rest on the bottom of your library in a random order. Return that creature to its owner's hand at end of combat." (CR 508.4,
/// 401.4, 603.7a): its controller chooses what it attacks, and the delayed ability is about the permanent it became, so one that has
/// left the battlefield since stays where it went (CR 603.7c).
fn put_a_creature_attacking_until_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 6);
    g.look_at(you, &looked);
    let rule = Selection::of(select::up_to(1), &[select::CREATURE]).called("creature");
    let mut entered = None;
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), rule)?.first() {
        entered = Some(hand::put_tapped_and_attacking(g, card, you, item.object)?);
        g.end_sentence();
    }
    library::rest_to_bottom_in_random_order(g, you, &looked);
    // A card exiled instead of entering (CR 614.1a) has made no creature to return.
    if let Some(creature) = entered.filter(|&id| g.is_on_battlefield(id)) {
        g.end_sentence();
        delayed::at_end_of_combat(g, item, 0, Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKERS_DECLARED, creature_attacks_with_another),
        put_a_creature_attacking_until_end_of_combat,
        "Whenever Arthur and at least one other creature attack, look at the top six cards of your library. You may put a creature card from among them onto the battlefield tapped and attacking. Put the rest on the bottom of your library in a random order. Return that creature to its owner's hand at end of combat.",
    )],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, "Return that creature to its owner's hand at end of combat.")],
    ..oracle::ARTHUR_MARIGOLD_KNIGHT
};
