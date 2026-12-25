use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may mill two cards." (CR 701.17a)
fn may_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_mill(g, item, 2)
}

/// "Whenever one or more land cards are put into your graveyard from anywhere for the first time each turn" (CR 603.2c, 603.4):
/// the land-card matcher, and no land card was put into the controller's graveyard earlier this turn - on any player's turn,
/// in any batch, whether or not this enchantment was on the battlefield then. The history ends before the events being judged,
/// so the batch that is judged is not one of the earlier ones; a second batch later in the turn finds the first and does nothing.
fn first_land_cards_into_your_graveyard_this_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::land_cards_put_into_your_graveyard(q, me, event)?;
    let earlier = q.history().this_turn().iter().any(|r| {
        matches!(&r.event, Event::ZoneChange { new, to, .. }
            if *to == Zone::graveyard(me.controller) && !q.obj(*new).token && q.chars(*new).is(CardType::Land))
    });
    if earlier { None } else { Some(fired) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            may_mill_two,
            "At the beginning of your upkeep, you may mill two cards. (You may put the top two cards of your library into your graveyard.)",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, first_land_cards_into_your_graveyard_this_turn).for_the_first_time(),
            tokens::create_insects::<1>,
            "Whenever one or more land cards are put into your graveyard from anywhere for the first time each turn, create a 1/1 green Insect creature token.",
        ),
    ],
    ..oracle::CRAWLING_SENSATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
