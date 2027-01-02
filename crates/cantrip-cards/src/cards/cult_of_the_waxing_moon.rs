use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever a permanent you control transforms into a non-Human creature" (CR 701.27a, 603.2): turned over (or converted, CR
/// 701.27f), and the face it now shows is a creature without "Human", a word of this text (CR 612.2), whatever it was before
/// (the 2016-04-08 ruling). A permanent put onto the battlefield transformed did not transform (the other ruling).
fn yours_transforms_into_a_non_human_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (Event::Transformed { object } | Event::Converted { object }) = event else { return None };
    let chars = q.chars(*object);
    let human = q.words(me.source).subtype(Subtype::Human);
    if q.controller(*object) == me.controller && chars.is(CardType::Creature) && !chars.has_subtype(human) {
        Fired::PLAIN
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TRANSFORMED, yours_transforms_into_a_non_human_creature),
        tokens::create_a_wolf,
        "Whenever a permanent you control transforms into a non-Human creature, create a 2/2 green Wolf creature token.",
    )],
    ..oracle::CULT_OF_THE_WAXING_MOON
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
