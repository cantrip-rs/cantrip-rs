use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that's white, blue, black, or red" (CR 603.2, 105.2): one trigger for a spell of any of the four
/// colors. Judged on the spell as it is on the stack (CR 601.2i). The color words are words of the Dryad's text (CR 612).
fn you_cast_a_white_blue_black_or_red_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == q.controller(source) => {
            let words = q.words(source);
            let colors = q.chars(*spell).colors;
            if [Color::White, Color::Blue, Color::Black, Color::Red].into_iter().any(|c| colors.has(words.color(c))) {
                Fired::PLAIN
            } else {
                None
            }
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, you_cast_a_white_blue_black_or_red_spell),
        plus_one_counter_on_this,
        "Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this creature.",
    )],
    ..oracle::QUIRION_DRYAD
};
