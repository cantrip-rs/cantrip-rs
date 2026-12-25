use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

fn creature_with_flying(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let c = q.chars(card);
        c.is(CardType::Creature) && c.has(Keyword::Flying)
    })
}

const FLYING_CREATURE: select::Part = select::part(&(creature_with_flying as SelectFn), 0, "");

/// "a creature card with flying" (CR 205.2a): the search's selection, one card, of a creature that has flying.
const CREATURE_CARD_WITH_FLYING: select::Selection = select::Selection::of(select::up_to(1), &[FLYING_CREATURE]).called("creature card with flying");

/// "Whenever Isperia deals combat damage to a player, choose a card name. That player reveals their hand. If a card with the chosen
/// name is revealed this way, search your library for a creature card with flying, reveal it, put it into your hand, then shuffle"
/// (CR 201.4, 701.20a, 701.23). The name is chosen by Isperia's controller, as the ability resolves; the revealed hand is the
/// damaged player's (`StackItem::subject`). The search, and so the shuffle, happen only if a card with the chosen name is in hand.
fn choose_a_name_and_search_for_a_flier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that) = item.subject else { return Ok(()) };
    let Some(name) = effects::name_a_card(g, item, NameKind::ANY, None)? else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(that)).to_vec();
    g.reveal(that, &hand);
    if hand.iter().any(|&card| library::object_has_name(g, card, name)) {
        library::find_to_hand(g, item.controller, item.object, CREATURE_CARD_WITH_FLYING, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        choose_a_name_and_search_for_a_flier,
        "Whenever Isperia deals combat damage to a player, choose a card name. That player reveals their hand. If a card with the chosen name is revealed this way, search your library for a creature card with flying, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::ISPERIA_THE_INSCRUTABLE
};
