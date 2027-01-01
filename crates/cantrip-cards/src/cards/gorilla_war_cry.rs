use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, effects};
use cantrip_oracle as oracle;

/// "All creatures gain menace until end of turn. Draw a card at the beginning of the next turn's upkeep." (CR 611.2c, 603.7).
fn war_cry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::all_creatures_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace]).0 }>(g, item)?;
    g.end_sentence();
    delayed::draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    cast_only_if: Some(combat::cast_only_before_blockers),
    spell: spell(&[], war_cry),
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::GORILLA_WAR_CRY
};
