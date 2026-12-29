use cantrip_api::*;
use cantrip_mechanics::library::rest_to_bottom_in_random_order;
use cantrip_mechanics::{choose, select, statics, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "As long as you have one or fewer cards in hand" (CR 604.1, 613.1f): only Djeru and Hazoret, while its controller's hand allows.
fn itself_with_at_most_one_card_in_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().zone(Zone::hand(q.controller(source))).len() <= 1
}

fn have_vigilance_and_haste(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_vigilance(view, source, chars);
    statics::have_haste(view, source, chars);
}

/// "Look at the top six cards of your library. You may exile a legendary creature card from among them. Put the rest on the
/// bottom of your library in a random order. Until end of turn, you may cast the exiled card without paying its mana cost."
/// (CR 401.4, 608.2c, 118.9, 601.3): the card is cast, so at its normal timing and with its additional costs, X being 0 (the
/// rulings). Only one that really reached exile may be cast.
fn look_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 6);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::LEGENDARY_CREATURE_CARD)?;
    let exiled = g.exile_all(&chosen);
    rest_to_bottom_in_random_order(g, you, &looked);
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, you, grant);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_with_at_most_one_card_in_hand,
        have_vigilance_and_haste,
        "As long as you have one or fewer cards in hand, Djeru and Hazoret has vigilance and haste.",
    )],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        look_and_exile,
        "Whenever Djeru and Hazoret attacks, look at the top six cards of your library. You may exile a legendary creature card from among them. Put the rest on the bottom of your library in a random order. Until end of turn, you may cast the exiled card without paying its mana cost.",
    )],
    ..oracle::DJERU_AND_HAZORET
};
