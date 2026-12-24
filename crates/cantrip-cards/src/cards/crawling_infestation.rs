use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may mill two cards." (CR 701.17a)
fn may_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_mill(g, item, 2)
}

/// "Whenever one or more creature cards are put into your graveyard from anywhere during your turn" (CR 603.2c): the
/// creature-card matcher (any zone, into the controller's graveyard), asked only while it is the controller's turn, as the
/// cards move. Cards put in on an opponent's turn do not count.
fn creature_cards_into_your_graveyard_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.state().turn.active != me.controller {
        return None;
    }
    triggers::creature_cards_put_into_your_graveyard(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            may_mill_two,
            "At the beginning of your upkeep, you may mill two cards. (You may put the top two cards of your library into your graveyard.)",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_cards_into_your_graveyard_during_your_turn),
            tokens::create_insects::<1>,
            "Whenever one or more creature cards are put into your graveyard from anywhere during your turn, create a 1/1 green Insect creature token. This ability triggers only once each turn.",
        )
        .once_per_batch()
        .triggers_each_turn(1),
    ],
    ..oracle::CRAWLING_INFESTATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
