use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::library::object_has_name;
use cantrip_oracle as oracle;

/// "Your opponents can't cast spells with the chosen name" (CR 101.2, 601.3): a spell cast by a player other than this
/// enchantment's controller, judged by its name as it would be cast. Nothing is barred while no name is chosen.
fn opponents_cant_cast_the_chosen_name(q: &dyn Query, asker: &Asker, caster: PlayerId, spell: ObjectId) -> bool {
    let Some(name) = q.state().chosen_card(q.linked_to(asker)) else { return true };
    caster == asker.controller || !object_has_name(q, spell, name)
}

/// "Prevent all damage that would be dealt to you and permanents you control by sources with the chosen name" (CR 615.1): the
/// damage's source has the chosen name (CR 201.2), and it is dealt to the enchantment's controller or to a permanent they control.
fn damage_to_you_or_yours_by_the_chosen_name(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    let Some(name) = q.state().chosen_card(q.linked_to(asker)) else { return false };
    let to_you = matches!(d.target, Target::Player(player) if player == asker.controller);
    let to_yours = matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && q.controller(id) == asker.controller);
    object_has_name(q, d.source, name) && (to_you || to_yours)
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::as_this_enters_choose_a_card_name),
    spell_rules: &[opponents_cant_cast_the_chosen_name],
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to you and permanents you control by sources with the chosen name",
        applies: damage_to_you_or_yours_by_the_chosen_name,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::GIDEONS_INTERVENTION
};
