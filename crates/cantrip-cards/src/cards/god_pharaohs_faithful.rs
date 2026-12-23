use cantrip_api::*;
use cantrip_mechanics::effects::gain_one_life;
use cantrip_oracle as oracle;

/// "Whenever you cast a blue, black, or red spell" (CR 603.2, 105.2): one trigger for a spell of any of the three colors, however
/// many of them it is, since one cast is one event (CR 603.2c). Judged on the spell as it is on the stack (CR 601.2i).
fn you_cast_a_blue_black_or_red_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == q.controller(source) => {
            let words = q.words(source);
            let colors = q.chars(*spell).colors;
            if [Color::Blue, Color::Black, Color::Red].into_iter().any(|c| colors.has(words.color(c))) {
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
        when(EventMask::SPELL_CAST, you_cast_a_blue_black_or_red_spell),
        gain_one_life,
        "Whenever you cast a blue, black, or red spell, you gain 1 life.",
    )],
    ..oracle::GOD_PHARAOHS_FAITHFUL
};
