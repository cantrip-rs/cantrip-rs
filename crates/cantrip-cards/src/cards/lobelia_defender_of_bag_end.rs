use cantrip_api::*;
use cantrip_mechanics::library::may_look_at_exiled;
use cantrip_mechanics::{effects, targets, top_of_library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Look at the top card of each opponent's library and exile those cards face down." (CR 701.20e, 406.3): exiled together,
/// linked to Lobelia (CR 607.2a). Her controller, who looked at them, may go on looking at them; no one else may, their
/// owners included. An opponent with an empty library loses none.
fn exile_each_opponents_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut tops = Vec::new();
    for opponent in g.state().opponents(you).collect::<Vec<_>>() {
        tops.extend(top_of_library(g, opponent, 1));
    }
    g.look_at(you, &tops);
    let exiled = g.exile_face_down(&tops, Some(g.linked(item)));
    g.look_at(you, &exiled);
    Ok(())
}

/// "Until end of turn, you may play a card exiled with Lobelia without paying its mana cost." (CR 607.2a, 118.9, 305.1): one
/// card, a land among them under the ordinary land-play rules. An offer to play a card names it, so a player who took control
/// of Lobelia and may not look at the cards is offered none of them.
fn may_play_an_exiled_card_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let link = g.linked(item);
    if g.exiled_with(link).into_iter().all(|card| may_look_at_exiled(g, you, card)) {
        let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
        g.allow_play_exiled_with(link, you, grant, true);
    }
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(may_play_an_exiled_card_free, "Until end of turn, you may play a card exiled with Lobelia without paying its mana cost."),
    mode(effects::each_opponent_loses_life_you_gain_life::<2>, "Each opponent loses 2 life and you gain 2 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            exile_each_opponents_top_card,
            "When Lobelia enters, look at the top card of each opponent's library and exile those cards face down.",
        ),
        modal_ability(
            TAP.and(sacrifice(1, targets::filters::artifact)),
            &MODAL,
            "{T}, Sacrifice an artifact: Choose one \u{2014} until end of turn, you may play a card exiled with Lobelia without paying its mana cost; or each opponent loses 2 life and you gain 2 life.",
        ),
    ],
    ..oracle::LOBELIA_DEFENDER_OF_BAG_END
};
