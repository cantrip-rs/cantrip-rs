use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "if a player discarded a card this turn" (CR 603.4): any player's discard this turn, a player who has since left the game
/// included (CR 800.4i), asked as the ability would trigger and as it resolves.
fn a_player_discarded_a_card_this_turn(q: &dyn Query, _: &Asker) -> bool {
    q.state().seats().any(|p| history::cards_discarded_this_turn(q, p) > 0)
}

/// The 1/1 black Bird creature token with flying and "This token can't block." (CR 111.4, 702.9, 509.1b).
pub static BIRD: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    text: "This token can't block.",
    ..token!(Bird)
};

/// "At the beginning of each end step, if a player discarded a card this turn, create a 1/1 black Bird creature token with flying
/// and 'This token can't block.'" (CR 603.4, 701.7a): one token per such end step, under this creature's controller.
fn create_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BIRD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_END_STEP,
            create_bird,
            "At the beginning of each end step, if a player discarded a card this turn, create a 1/1 black Bird creature token with flying and \"This token can't block.\"",
        )
        .condition(a_player_discarded_a_card_this_turn),
        ability(cost("{3}{B}, {T}"), effects::each_opponent_discards_a_card, "{3}{B}, {T}: Each opponent discards a card. Activate only as a sorcery.")
            .sorcery_speed(),
    ],
    ..oracle::THE_RAVEN_MAN
};

pub static EXTRA: &[&CardDef] = &[&BIRD];
