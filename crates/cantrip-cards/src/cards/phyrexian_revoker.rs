use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Activated abilities of sources with the chosen name can't be activated" (CR 602.5): mana abilities too, unlike Pithing
/// Needle's family; a source is anything with the name, in any zone it has the ability in; no name chosen stops nothing.
fn chosen_name_abilities_barred(q: &dyn Query, asker: &Asker, _: PlayerId, source: ObjectId, _: &ActivatedDef) -> bool {
    !q.state().chosen_card(q.linked_to(asker)).is_some_and(|name| library::object_has_name(q, source, name))
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::as_this_enters_choose_a_nonland_card_name),
    activation_rules: &[chosen_name_abilities_barred],
    ..oracle::PHYREXIAN_REVOKER
};
