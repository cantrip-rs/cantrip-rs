use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Remove an omen counter from this artifact. Then if it has no omen counters on it, transform it." (CR 122.1, 608.2c).
fn remove_an_omen_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::remove_a_counter_from_this::<{ CounterKind::Omen as usize }>(g, item)?;
    if g.obj(item.object).counters(CounterKind::Omen) == 0 {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CanBlockOnlyCreaturesWithFlying]),
    abilities: &[ability(cost("{3}{U}"), effects::draw_then_discard::<2, 1>, "{3}{U}: Draw two cards, then discard a card.")],
    ..oracle::CIPHERBOUND_SPIRIT
};

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Omen as usize }, 3>),
    abilities: &[
        ability(
            cost("{1}{U}, {T}"),
            library::look_at_top_two_put_one_into_your_graveyard,
            "{1}{U}, {T}: Look at the top two cards of your library. Put one of them into your graveyard.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_cards_put_into_your_graveyard),
            remove_an_omen_then_transform,
            "Whenever a creature card is put into your graveyard from anywhere, remove an omen counter from this artifact. Then if it has no omen counters on it, transform it.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::SOULCIPHER_BOARD
};
