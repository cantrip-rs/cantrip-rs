use cantrip_api::*;
use cantrip_mechanics::{effects, history, library::exile_your_top_card_with_this, targets, triggers::YOUR_UPKEEP, your_turn};
use cantrip_oracle as oracle;


/// "During your turn, if an opponent lost life this turn, you may play lands and cast spells from among cards exiled with this
/// enchantment": judged as the card would be played, so life lost before this enchantment entered counts.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && your_turn(q, asker) && history::an_opponent_lost_life(q, asker) && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_UPKEEP, exile_your_top_card_with_this, "At the beginning of your upkeep, exile the top card of your library."),
        ability(cost("{3}{R}"), effects::damage_first_target::<1>, "{3}{R}: This enchantment deals 1 damage to target opponent or planeswalker.")
            .targets(&[targets::OPPONENT_OR_PLANESWALKER]),
    ],
    exile_casts: &[ExileCast {
        text: "During your turn, if an opponent lost life this turn, you may play lands and cast spells from among cards exiled with this enchantment.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::THEATER_OF_HORRORS
};
