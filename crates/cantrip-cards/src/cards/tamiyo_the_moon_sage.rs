use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Draw a card for each tapped creature target player controls." (CR 121.2, 608.2h): counted as it resolves.
fn draw_for_tapped_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let tapped = g.permanents_of(player).into_iter().filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature)).count();
    effects::draw(g, item, tapped as u32)
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

const RETURN_IT: Question = Question::new(
    "Tamiyo",
    "return the card to your hand?",
    "Tamiyo's emblem: the card just put into your graveyard goes to your hand",
    "Return it",
    "Leave it",
);

/// "You may return it to your hand." (CR 608.2d): the card as it is in the graveyard, if it has not moved since (CR 400.7).
fn may_return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    if g.obj(card).zone.is(ZoneKind::Graveyard) && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&RETURN_IT))? {
        delayed::return_subject_to_hand(g, item)?;
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Tamiyo, the Moon Sage emblem",
    has_cost: false,
    play_rules: &[PlayRule::MaximumHandSize(None)],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::a_card_is_put_into_your_graveyard),
        may_return_it,
        "Whenever a card is put into your graveyard from anywhere, you may return it to your hand.",
    )],
    text: "You have no maximum hand size.\nWhenever a card is put into your graveyard from anywhere, you may return it to your hand.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::tap_and_keep_tapped, "+1: Tap target permanent. It doesn't untap during its controller's next untap step.")
            .targets(&[targets::PERMANENT]),
        ability(loyalty(-2), draw_for_tapped_creatures, "\u{2212}2: Draw a card for each tapped creature target player controls.")
            .targets(&[targets::PLAYER]),
        ability(
            loyalty(-8),
            emblem,
            "\u{2212}8: You get an emblem with \"You have no maximum hand size\" and \"Whenever a card is put into your graveyard from anywhere, you may return it to your hand.\"",
        ),
    ],
    ..oracle::TAMIYO_THE_MOON_SAGE
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
