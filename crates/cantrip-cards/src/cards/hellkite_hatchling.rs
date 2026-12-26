use cantrip_api::*;
use cantrip_mechanics::{devour, statics};
use cantrip_oracle as oracle;

const STATIC_TEXT: &str = "This creature has flying and trample if it devoured a creature.";

/// Whether this creature devoured a creature when it entered (CR 702.82b). It keeps the abilities without its counters.
fn itself_if_it_devoured_a_creature(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && devour::devoured_a_creature(q, source)
}

/// Flying and trample are both layer 6 abilities (CR 613.1f), so one static grants both; a `.continues()` second
/// static must sit in a later layer (CR 613.6), or the card fails to load.
fn flying_and_trample(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    statics::have_trample(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    statics: &[static_ability(Layer::Ability, itself_if_it_devoured_a_creature, flying_and_trample, STATIC_TEXT)],
    ..oracle::HELLKITE_HATCHLING
};
