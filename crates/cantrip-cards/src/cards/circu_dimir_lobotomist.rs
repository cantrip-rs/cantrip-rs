use cantrip_api::*;
use cantrip_mechanics::{statics, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of target player's library" (CR 701.13a), face up and as exiled with Circu (CR 607.2a), for its last ability.
fn exile_the_top_card_of_target_players_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.exile_with(&top_of_library(g, player, 1), g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            exile_the_top_card_of_target_players_library,
            "Whenever you cast a blue spell, exile the top card of target player's library.",
        )
        .targets(&[targets::PLAYER]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            exile_the_top_card_of_target_players_library,
            "Whenever you cast a black spell, exile the top card of target player's library.",
        )
        .targets(&[targets::PLAYER]),
    ],
    spell_rules: &[statics::opponents_cant_cast_spells_named_as_exiled_card],
    ..oracle::CIRCU_DIMIR_LOBOTOMIST
};
