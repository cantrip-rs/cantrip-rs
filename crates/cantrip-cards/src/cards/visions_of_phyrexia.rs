use cantrip_api::*;
use cantrip_mechanics::{history, library, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you didn't play a card from exile this turn" (CR 603.4, 701.18b): no spell that is a card was cast from exile by you, a
/// copy not being a card (CR 707.12), and no land was played from exile by you.
fn you_played_no_card_from_exile_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let you = asker.controller;
    let cast = q.history().casts_by(you).any(|c| c.from == ZoneKind::Exile && q.obj(c.spell).is_card());
    let played = q.history().select(EventQuery::kind(EventMask::LAND_PLAYED).this_turn().player(you)).any(|r| {
        matches!(r.event, Event::LandPlayed { land, .. } if history::land_played_from(q, land).is_some_and(|from| from.is(ZoneKind::Exile)))
    });
    !cast && !played
}

/// "Create a tapped Powerstone token." (CR 111.10h)
fn create_a_powerstone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped_powerstone(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            library::exile_top_card_play_this_turn,
            "At the beginning of your upkeep, exile the top card of your library. You may play that card this turn.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            create_a_powerstone,
            "At the beginning of your end step, if you didn't play a card from exile this turn, create a tapped Powerstone token.",
        )
        .condition(you_played_no_card_from_exile_this_turn),
    ],
    ..oracle::VISIONS_OF_PHYREXIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
