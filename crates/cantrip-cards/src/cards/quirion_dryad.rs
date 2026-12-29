use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::you_cast_a_spell_of_color;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that's white, blue, black, or red" (CR 603.2, 105.2): one trigger for a spell of any of the four
/// colors, however many of them it is (the ruling).
fn you_cast_a_white_blue_black_or_red_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    you_cast_a_spell_of_color::<{ Color::White as u8 }>(q, me, event)
        .or_else(|| you_cast_a_spell_of_color::<{ Color::Blue as u8 }>(q, me, event))
        .or_else(|| you_cast_a_spell_of_color::<{ Color::Black as u8 }>(q, me, event))
        .or_else(|| you_cast_a_spell_of_color::<{ Color::Red as u8 }>(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_white_blue_black_or_red_spell),
        effects::plus_one_counter_on_this,
        "Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this creature.",
    )],
    ..oracle::QUIRION_DRYAD
};
