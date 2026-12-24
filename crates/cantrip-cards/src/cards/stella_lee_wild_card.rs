use cantrip_api::*;
use cantrip_mechanics::{copy, flurry, library, targets};
use cantrip_oracle as oracle;

/// "Activate only if you've cast three or more spells this turn" (CR 601.2i, 602.5): the casts of this turn by the ability's
/// controller, copies not among them (CR 707.10). Read as the ability is activated.
fn you_cast_three_or_more_spells_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().casts_by(asker.controller).count() >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever you cast your second spell each turn" (flurry, CR 603.2) exiles the top card, playable until the end of your next turn.
        flurry::trigger(
            "Whenever you cast your second spell each turn, exile the top card of your library. Until the end of your next turn, you may play that card.",
            library::exile_top_card_play_until_end_of_next_turn,
        ),
        ability(TAP, copy::copy_target_spell, "{T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy. Activate only if you've cast three or more spells this turn.")
            .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL])
            .condition(you_cast_three_or_more_spells_this_turn),
    ],
    ..oracle::STELLA_LEE_WILD_CARD
};
