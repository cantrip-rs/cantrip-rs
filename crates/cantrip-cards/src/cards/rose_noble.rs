use cantrip_api::*;
use cantrip_mechanics::doctors_companion::has_doctors_companion;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a Doctor spell or creature spell with doctor's companion" (CR 603.2, 205.3m, 702.124m): a spell that is both is
/// one trigger (CR 603.2c). "Doctor" is a word of its text (CR 612.2).
fn you_cast_a_doctor_or_a_companion(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let chars = q.chars(*spell);
    let doctor = chars.has_subtype(q.words(me.source).subtype(Subtype::Doctor));
    if *player == me.controller && (doctor || chars.is(CardType::Creature) && has_doctors_companion(q, *spell)) {
        Fired::PLAIN
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_doctor_or_a_companion),
            |g, item| effects::draw(g, item, 1),
            "Whenever you cast a Doctor spell or creature spell with doctor's companion, draw a card.",
        ),
    ],
    ..oracle::ROSE_NOBLE
};
