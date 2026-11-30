use cantrip_api::*;
use cantrip_mechanics::chosen_type::{creatures_you_control_of_chosen_type, enters_choosing_a_creature_type, you_cast_chosen_type};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::creature_spell_you_cast;
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell of the chosen type" (CR 603.2, 601.2i): a spell you cast that is a creature spell
/// and is the type chosen as this artifact entered (CR 205.3m, 607.2d), as it is on the stack. A kindred spell of that
/// type is no creature spell, and does not count.
fn you_cast_creature_spell_of_chosen_type(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    creature_spell_you_cast(q, asker, event)?;
    you_cast_chosen_type(q, asker, event)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_creature_spell_of_chosen_type),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast a creature spell of the chosen type, draw a card.",
    )],
    statics: &[static_ability(Layer::PtModify, creatures_you_control_of_chosen_type, plus_pt::<1, 1>, "Creatures you control of the chosen type get +1/+1.")],
    ..oracle::VANQUISHERS_BANNER
};
