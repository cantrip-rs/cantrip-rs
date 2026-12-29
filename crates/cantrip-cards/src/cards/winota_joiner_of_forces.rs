use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, effects, hand, library, top_of_library};
use cantrip_oracle as oracle;

/// "Whenever a non-Human creature you control attacks" (CR 508.1m, 612.2): each declared attacker that is a creature of yours without
/// the Human type, Winota included if she is one.
fn non_human_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. }
            if q.controller(*attacker) == me.controller && !q.chars(*attacker).has_subtype(q.words(me.source).subtype(Subtype::Human)) =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "A Human creature card", the type read through the words of Winota's text (CR 612.2).
const HUMAN_CREATURE_CARD: Selection = Selection::of(select::up_to(1), &[select::CREATURE, select::subtype_card(Subtype::Human)]).called("Human creature");

/// "Look at the top six cards of your library. You may put a Human creature card from among them onto the battlefield tapped and
/// attacking. It gains indestructible until end of turn. Put the rest of the cards on the bottom of your library in a random
/// order." (CR 508.4, 608.2c, 401.4): the card attacks the player or planeswalker its controller chooses, and enters tapped and not
/// attacking with nothing to attack; restrictions on declaring attackers don't apply to it (CR 508.4c).
fn look_for_a_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 6);
    g.look_at(you, &looked);
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), HUMAN_CREATURE_CARD)?.first() {
        let entered = hand::put_tapped_and_attacking(g, card, you, item.object)?;
        g.end_sentence();
        if g.is_on_battlefield(entered) {
            effects::gain_indestructible_until_end_of_turn(g, item.object, entered);
        }
        g.end_sentence();
    }
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, non_human_creature_you_control_attacks),
        look_for_a_human,
        "Whenever a non-Human creature you control attacks, look at the top six cards of your library. You may put a Human creature card from among them onto the battlefield tapped and attacking. It gains indestructible until end of turn. Put the rest of the cards on the bottom of your library in a random order.",
    )],
    ..oracle::WINOTA_JOINER_OF_FORCES
};
