use cantrip_api::*;
use cantrip_mechanics::lands::may_search_for_a_plains_tapped;
use cantrip_mechanics::{effects, lands_you_control, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player who controls more lands than you" (CR 510.2, 603.2): the damage is
/// this creature's own combat damage to a player, greater than zero, and that player controls more lands than the ability's
/// controller, counted as the trigger is checked. The damaged player is the trigger's subject.
fn deals_combat_damage_to_a_player_with_more_lands(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::deals_combat_damage_to_player_subject(q, asker.source, event)?;
    let Target::Player(player) = fired.subject else { return None };
    (lands_you_control(q, player) > lands_you_control(q, asker.controller)).then_some(fired)
}

/// "return it to its owner's hand. If you do, you may search your library for a Plains card, put it onto the battlefield tapped,
/// then shuffle" (CR 400.3, 701.23). The return is not optional; the search is asked, and only follows a return that was begun,
/// wherever the Hawk ended up (CR 118.12; `effects::moved_this_way`): exiled instead by another effect, it still searches.
fn return_this_then_may_search_for_a_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned = effects::moved_this_way(g, &[item.object], |g| {
        g.return_to_hand(&[item.object]);
    });
    if !returned.is_empty() {
        may_search_for_a_plains_tapped(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, deals_combat_damage_to_a_player_with_more_lands),
        return_this_then_may_search_for_a_plains,
        "When this creature deals combat damage to a player who controls more lands than you, return it to its owner's hand. If you do, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::CARTOGRAPHERS_HAWK
};
