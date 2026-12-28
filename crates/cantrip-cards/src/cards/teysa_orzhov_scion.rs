use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "A white creature" (CR 105.2, 612): a creature that is white, alone or among other colors, "white" read through the text.
fn white_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && chars.colors.has(q.words(asker.source).color(Color::White))
}

/// "Whenever another black creature you control dies" (CR 700.4, 603.10a, 105.2): a creature other than this one that was black as it
/// last was, under the controller it last had.
fn another_black_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| {
        let chars = q.chars(old);
        chars.is(CardType::Creature) && chars.colors.has(q.words(me.source).color(Color::Black))
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The creatures sacrificed may include Teysa herself (CR 701.21a).
        ability(sacrifice(3, white_creature), effects::exile_first_target, "Sacrifice three white creatures: Exile target creature.")
            .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_black_creature_dies),
            tokens::create_a_white_flying_spirit,
            "Whenever another black creature you control dies, create a 1/1 white Spirit creature token with flying.",
        ),
    ],
    ..oracle::TEYSA_ORZHOV_SCION
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
