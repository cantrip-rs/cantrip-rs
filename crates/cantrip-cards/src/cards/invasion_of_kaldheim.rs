use cantrip_api::*;
use cantrip_mechanics::{effects, hand, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you discard a land card" (CR 701.9a): discarded for any reason, this enchantment's own cost among them (CR 603.2).
fn you_discard_a_land_card(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match (event, hand::discarded_card(q, event)) {
        (Event::Discarded { player, .. }, Some((_, Some(chars)))) if *player == me.controller && chars.is(CardType::Land) => Fired::PLAIN,
        _ => None,
    }
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(discard(1, targets::filters::land), effects::damage_first_target::<2>, "Discard a land card: Pyre of the World Tree deals 2 damage to any target.")
            .targets(&[targets::ANY]),
        triggered(
            when_asked(EventMask::DISCARDED, you_discard_a_land_card),
            library::exile_top_card_play_this_turn,
            "Whenever you discard a land card, exile the top card of your library. You may play that card this turn.",
        ),
    ],
    ..oracle::PYRE_OF_THE_WORLD_TREE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        hand::exile_your_hand_draw_that_many_and_may_play_the_exiled,
        "When this Siege enters, exile all cards from your hand, then draw that many cards. Until the end of your next turn, you may play cards exiled this way.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_KALDHEIM
};
