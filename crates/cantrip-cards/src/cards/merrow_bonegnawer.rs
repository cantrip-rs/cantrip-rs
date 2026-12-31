use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{T}: Target player exiles a card from their graveyard." The exile is not linked to this creature.
        ability(TAP, effects::target_player_exiles_a_card_from_their_graveyard, "{T}: Target player exiles a card from their graveyard.")
            .targets(&[targets::PLAYER]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            effects::may_untap_this_if_tapped,
            "Whenever you cast a black spell, you may untap this creature.",
        ),
    ],
    ..oracle::MERROW_BONEGNAWER
};
