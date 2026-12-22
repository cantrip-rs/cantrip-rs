use cantrip_api::*;
use cantrip_mechanics::{effects, targets, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// An untapped white creature you control (CR 105.2, 118.3), its color word read as this spell's text has it now (CR 612.2).
fn untapped_white_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_creature_you_control(q, asker, id) && q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_first_strike::<1, 0>),
    splice: Some(Splice::onto_arcane(tap_untapped(1, untapped_white_creature_you_control))),
    ..oracle::HUNDRED_TALON_STRIKE
};
