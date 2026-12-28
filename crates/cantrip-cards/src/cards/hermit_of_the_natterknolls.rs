use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, werewolves, your_turn};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a spell during your turn" (CR 601.2i, 603.2): judged as the spell is cast; the ability draws even if
/// that spell is countered before it resolves (the 2016-04-08 ruling).
fn an_opponent_casts_a_spell_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if your_turn(q, me) { triggers::an_opponent_casts_a_spell(q, me, event) } else { None }
}

const OPPONENT_CASTS_ON_YOUR_TURN: Trigger = when_asked(EventMask::SPELL_CAST, an_opponent_casts_a_spell_during_your_turn);

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            OPPONENT_CASTS_ON_YOUR_TURN,
            |g, item| effects::draw(g, item, 2),
            "Whenever an opponent casts a spell during your turn, draw two cards.",
        ),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::LONE_WOLF_OF_THE_NATTERKNOLLS
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(OPPONENT_CASTS_ON_YOUR_TURN, effects::draw_a_card, "Whenever an opponent casts a spell during your turn, draw a card."),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::HERMIT_OF_THE_NATTERKNOLLS
};
